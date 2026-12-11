#!/usr/bin/env python3
"""Generate crates/nucode/src/boards/*.rs from nucode-boards and the HAL peripheral lists.

Usage: tools/gen_boards.py [--stm32-generated PATH]
The nRF peripheral lists are read from the embassy-nrf source in the cargo registry.
The STM32 list is read from embassy-stm32's build output (_generated.rs).
"""
import glob, json, os, re, subprocess, sys, tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "crates/nucode/src/boards")
NRF_FILES = {"nrf52832": "nrf52832", "nrf52840": "nrf52840", "nrf54l05-app-s": "nrf54l05_app",
             "nrf54l15-app-s": "nrf54l15_app", "nrf54lm20-app-s": "nrf54lm20_app",
             "nrf5340-app-s": "nrf5340_app", "nrf9151-s": "nrf9120"}


def registry_dir(prefix):
    hits = sorted(glob.glob(os.path.expanduser(f"~/.cargo/registry/src/*/{prefix}-*")))
    hits = [h for h in hits if re.search(rf"/{prefix}-\d", h)]
    if not hits:
        sys.exit(f"{prefix} not in the cargo registry; run `cargo fetch` in examples/ first")
    return hits[-1]


def feature_closure(cargo_toml, enabled):
    feats = tomllib.load(open(cargo_toml, "rb"))["features"]
    seen, todo = set(), list(enabled)
    while todo:
        f = todo.pop()
        if f in seen:
            continue
        seen.add(f)
        for dep in feats.get(f, []):
            if "/" not in dep and not dep.startswith("dep:"):
                todo.append(dep)
    return seen


def eval_cfg(expr, feats):
    expr = expr.strip()
    m = re.fullmatch(r'feature\s*=\s*"([^"]+)"', expr)
    if m:
        return m.group(1) in feats
    for op, fn in (("not", lambda xs: not xs[0]), ("any", any), ("all", all)):
        if expr.startswith(op + "("):
            inner, parts, depth, cur = expr[len(op) + 1:-1], [], 0, ""
            for ch in inner:
                if ch == "," and depth == 0:
                    parts.append(cur); cur = ""
                    continue
                depth += ch == "("
                depth -= ch == ")"
                cur += ch
            if cur.strip():
                parts.append(cur)
            return fn([eval_cfg(p, feats) for p in parts])
    sys.exit(f"unsupported cfg expression: {expr}")


def nrf_peripherals(hal_features):
    chip = next(f for f in hal_features if f in NRF_FILES)
    src = registry_dir("embassy-nrf")
    feats = feature_closure(os.path.join(src, "Cargo.toml"), hal_features)
    text = open(os.path.join(src, "src/chips", NRF_FILES[chip] + ".rs")).read()
    body = re.search(r"peripherals!\s*\{(.*?)\n\}", text, re.S).group(1)
    names, cfgs = [], []
    for line in body.splitlines():
        line = line.strip()
        if not line or line.startswith("//"):
            continue
        m = re.fullmatch(r"#\[cfg\((.*)\)\]", line)
        if m:
            cfgs.append(m.group(1))
            continue
        for name in re.findall(r"[A-Za-z0-9_]+", line):
            if all(eval_cfg(c, feats) for c in cfgs):
                names.append(name)
        cfgs = []
    return names


def nrf_irq(hal_features, kind, instance):
    chip = next(f for f in hal_features if f in NRF_FILES)
    text = open(os.path.join(registry_dir("embassy-nrf"), "src/chips", NRF_FILES[chip] + ".rs")).read()
    macro = {"uart": "uarte", "i2c": "twim", "spi": "spim"}[kind]
    m = re.search(rf"impl_{macro}!\(\s*{instance}\s*,\s*\w+\s*,\s*(\w+)", text)
    if not m:
        sys.exit(f"no {macro} interrupt found for {instance}")
    return m.group(1)


def stm32_peripherals(path):
    text = open(path).read()
    body = text.split("peripherals_struct!(", 1)[1].split(");", 1)[0]
    return re.findall(r"[A-Za-z0-9_]+", body)


def pin_ident(family, port, pin):
    return f"P{chr(65 + port)}{pin}" if family == "stm32f4" else f"P{port}_{pin:02}"


def parse_pin(s):
    m = re.fullmatch(r"P(\d)_(\d+)", s)
    if m:
        return int(m[1]), int(m[2])
    m = re.fullmatch(r"P([A-H])(\d+)", s)
    return ord(m[1]) - 65, int(m[2])


def field_name(name):
    return re.sub(r"(led|button)0$", r"\1", name)


KIND = {"uart": "Uart", "i2c": "I2c", "spi": "Spi"}


def gen(prod, stm32_path):
    hal_krate = prod["hal"]
    is_nrf = hal_krate == "embassy-nrf"
    names = nrf_peripherals(prod["hal_features"]) if is_nrf else stm32_peripherals(stm32_path)
    claimed = set()
    for n in prod["leds"] + prod["buttons"]:
        claimed.add(n["pin"])
    for per in prod["peripherals"]:
        claimed.add(per["instance"])
        claimed.update(per["signals"].values())
    flash_periph = None
    if prod.get("storage"):
        if not is_nrf:
            flash_periph = "FLASH"
        else:
            flash_periph = "NVMC" if any(f in ("nrf52832", "nrf52840", "nrf5340-app-s", "nrf9151-s") for f in prod["hal_features"]) else "RRAMC"
        claimed.add(flash_periph)
    unknown = claimed - set(names)
    if unknown:
        sys.exit(f"{prod['id']}: {sorted(unknown)} are not peripherals of the HAL")
    free = [n for n in names if n not in claimed]
    crate = "embassy_nrf" if is_nrf else "embassy_stm32"
    o = [f"// @generated by tools/gen_boards.py from nucode-boards ({prod['id']}); do not edit.",
         f"//! {prod['name']} board support.", "", "#![allow(non_snake_case, unused_imports)]", "",
         "use crate::hal_glue::{self, Button, Led};", "use nucode_core::Polarity;",
         f"use {crate}::{{peripherals, Peri}};"]
    if prod["peripherals"]:
        o.append("use crate::hal_glue::{I2c, Spi, Uart};")
    if flash_periph == "NVMC":
        o += ["", "/// Reserved user-data flash.", "pub type Storage = nucode_core::Region<embassy_nrf::nvmc::Nvmc<'static>>;"]
    elif flash_periph == "RRAMC":
        o += ["", "/// Reserved user-data flash.", "pub type Storage = nucode_core::Region<embassy_nrf::rramc::Rramc<'static, embassy_nrf::rramc::Unbuffered>>;"]
    elif flash_periph == "FLASH":
        o += ["", "/// Reserved user-data flash.", "pub type Storage = nucode_core::Region<embassy_stm32::flash::Flash<'static, embassy_stm32::flash::Blocking>>;"]
    o += ["", "/// Peripherals that no onboard component uses; native HAL access.", "pub struct Free {"]
    o += [f"    pub {n}: Peri<'static, peripherals::{n}>," for n in free]
    o += ["}", "", f"/// Everything onboard {prod['name']}, plus the free peripherals in `p`.", "pub struct Board {"]
    leds = [(field_name(n["name"]), n) for n in prod["leds"]]
    buttons = [(field_name(n["name"]), n) for n in prod["buttons"]]
    for f, n in leds:
        pol = "(polarity unverified, treated as active-high)" if n["polarity"] == "unverified" else n["polarity"]
        o += [f"    /// LED on {n['pin']}, {pol}.", f"    pub {f}: Led,"]
    for f, n in buttons:
        o += [f"    /// Push button on {n['pin']}, {n['polarity']}.", f"    pub {f}: Button,"]
    if flash_periph:
        flash_origin = 0 if is_nrf else 0x0800_0000  # address base of the HAL flash driver, not the application region
        off, ln = prod["storage"]["origin"] - flash_origin, prod["storage"]["length"]
        o += [f"    /// Reserved user-data flash ({ln:#x} bytes), bounds-checked; owns the flash controller.", "    pub storage: Storage,"]
    for per in prod["peripherals"]:
        sig = ", ".join(f"{k}={v}" for k, v in per["signals"].items())
        o += [f"    /// {per['instance']} ({sig}).", f"    pub {per['name']}: {KIND[per['kind']]}<peripherals::{per['instance']}>,"]
    o += ["    /// Peripherals not claimed above.", "    pub p: Free,", "}", "", "impl Board {",
          "    /// Initializes the HAL with its default configuration and takes the board.",
          "    pub fn take() -> Self {", f"        Self::from_hal({crate}::init(Default::default()))", "    }", "",
          "    /// Initializes the HAL with `config` and takes the board.",
          f"    pub fn take_with(config: {crate}::{'config::Config' if is_nrf else 'Config'}) -> Self {{",
          f"        Self::from_hal({crate}::init(config))", "    }", "",
          "    /// Splits already-initialized HAL peripherals into the board.",
          f"    pub fn from_hal(p: {crate}::Peripherals) -> Self {{", "        Self {"]
    for f, n in leds:
        pol = "ActiveLow" if n["polarity"] == "active-low" else "ActiveHigh"
        o.append(f"            {f}: hal_glue::led(p.{n['pin']}, Polarity::{pol}),")
    for f, n in buttons:
        pol = "ActiveLow" if n["polarity"] == "active-low" else "ActiveHigh"
        o.append(f"            {f}: hal_glue::button(p.{n['pin']}, Polarity::{pol}),")
    if flash_periph:
        ctor = {"NVMC": "embassy_nrf::nvmc::Nvmc::new(p.NVMC)", "RRAMC": "embassy_nrf::rramc::Rramc::new(p.RRAMC)",
                "FLASH": "embassy_stm32::flash::Flash::new_blocking(p.FLASH)"}[flash_periph]
        o.append(f"            storage: nucode_core::Region::new({ctor}, {off:#x}, {ln:#x}),")
    for per in prod["peripherals"]:
        s = per["signals"]
        inst = f"p.{per['instance']}"
        opt = lambda k: f"Some(p.{s[k]}.into())" if k in s else "None"
        if per["kind"] == "uart":
            o.append(f"            {per['name']}: Uart::new({inst}, p.{s['TX']}.into(), p.{s['RX']}.into(), {opt('RTS')}, {opt('CTS')}),")
        elif per["kind"] == "i2c":
            o.append(f"            {per['name']}: I2c::new({inst}, p.{s['SDA']}.into(), p.{s['SCL']}.into()),")
        else:
            o.append(f"            {per['name']}: Spi::new({inst}, p.{s['SCK']}.into(), p.{s['MOSI']}.into(), p.{s['MISO']}.into(), {opt('CS')}),")
    if prod["peripherals"]:
        handler = {"uart": "uarte", "i2c": "twim", "spi": "spim"}
        binds = [f"    {nrf_irq(prod['hal_features'], per['kind'], per['instance'])} => {handler[per['kind']]}::InterruptHandler<peripherals::{per['instance']}>;" for per in prod["peripherals"]]
        mods = sorted({handler[per["kind"]] for per in prod["peripherals"]})
        tail = [f'#[cfg(feature = "irqs")]', f"use {crate}::{{{', '.join(mods)}}};", '#[cfg(feature = "irqs")]',
                f"{crate}::bind_interrupts!(pub struct Irqs {{"] + binds + ["});", ""]
        for per in prod["peripherals"]:
            t = f"peripherals::{per['instance']}"
            tail += ['#[cfg(feature = "irqs")]']
            if per["kind"] == "uart":
                tail += [f"impl Uart<{t}> {{", "    /// Opens the UART with the SDK's interrupt binding.",
                         "    pub fn open(self, config: uarte::Config) -> uarte::Uarte<'static> {", "        self.open_with(Irqs, config)", "    }", "}", ""]
            elif per["kind"] == "i2c":
                tail += [f"impl I2c<{t}> {{", "    /// Opens the bus with the SDK's interrupt binding and a 32-byte staging buffer for writes from flash.",
                         "    pub fn open(self, config: twim::Config) -> twim::Twim<'static> {",
                         "        static BUF: static_cell::StaticCell<[u8; 32]> = static_cell::StaticCell::new();",
                         "        self.open_with(Irqs, config, BUF.init([0; 32]))", "    }", "}", ""]
            else:
                tail += [f"impl Spi<{t}> {{", "    /// Opens the bus with the SDK's interrupt binding; returns the chip-select pin if the board has one.",
                         "    pub fn open(self, config: spim::Config) -> (spim::Spim<'static>, Option<Peri<'static, embassy_nrf::gpio::AnyPin>>) {",
                         "        self.open_with(Irqs, config)", "    }", "}", ""]
        o += [""] + tail[:0]
        EXTRA = tail
    else:
        EXTRA = []
    o += ["            p: Free {"] + [f"                {n}: p.{n}," for n in free] + ["            },", "        }", "    }", "}", ""]
    return "\n".join(o) + "\n" + "\n".join(EXTRA)


def main():
    stm32 = None
    if "--stm32-generated" in sys.argv:
        stm32 = sys.argv[sys.argv.index("--stm32-generated") + 1]
    raw = subprocess.check_output(["cargo", "run", "-q", "-p", "nucode-boards", "--features", "std", "--example", "catalog_json"], cwd=ROOT)
    os.makedirs(OUT, exist_ok=True)
    ids = []
    for prod in json.loads(raw):
        if prod["mcu"] is None or prod["support"] in ("blocked", "not-applicable"):
            continue
        feats = subprocess.check_output(["cargo", "run", "-q", "-p", "nucode-boards", "--features", "std", "--example", "hal_features", prod["id"]], cwd=ROOT).decode().split()
        prod["hal_features"] = feats
        if prod["hal"] == "embassy-stm32" and stm32 is None:
            sys.exit("pass --stm32-generated <embassy-stm32 _generated.rs> to generate STM32 boards")
        text = gen(prod, stm32)
        with open(os.path.join(OUT, f"{prod['id']}.rs"), "w") as f:
            f.write(text)
        ids.append(prod["id"])
    print("generated:", " ".join(ids))


if __name__ == "__main__":
    main()
