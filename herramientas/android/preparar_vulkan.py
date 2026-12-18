"""Aplica a wgpu-hal 30.0.2 el asignador Vulkan corregido en 31.0.1.

Uso desde la raíz (solo para Android, con Python 3.11 o posterior):
    python3 herramientas/android/preparar_vulkan.py
    cargo ndk -t arm64-v8a -P 28 build --locked --config target/vulkan.toml -p casa-android --profile android

La sustitución local de Cargo conserva el grafo de dependencias de Bevy 0.20.
No modifica el registro de Cargo. Retirar al actualizar a una versión con
https://github.com/gfx-rs/wgpu/pull/10264 y la corrección de pools vacíos.
"""
from hashlib import sha256
from pathlib import Path
import json
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target"
BASE = "30.0.2"
FIX = "31.0.1"
FIX_SHA = "97ba5a341557bbb85a670e1f710ea500d069013d4add5b23eea7548a3755e2db"
SOURCE = Path("src/vulkan/descriptor.rs")


def download(directory, version, digest):
    name = f"wgpu-hal-{version}.crate"
    archive = directory / name
    subprocess.run(["curl", "-fsSL", "--retry", "3", "-o", archive,
                    f"https://static.crates.io/crates/wgpu-hal/{name}"], check=True)
    if sha256(archive.read_bytes()).hexdigest() != digest:
        raise ValueError(f"SHA-256 incorrecto para {name}")
    return tarfile.open(archive, "r:gz")


def main():
    packages = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
    hal, = [p for p in packages if p["name"] == "wgpu-hal"]
    if hal["version"] != BASE:
        raise ValueError("Revisar la corrección de Mali antes de cambiar wgpu-hal")
    OUT.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        with download(Path(tmp), BASE, hal["checksum"]) as base:
            base.extractall(tmp, filter="data")
        with download(Path(tmp), FIX, FIX_SHA) as fixed:
            replacement = fixed.extractfile(f"wgpu-hal-{FIX}/{SOURCE}").read()
        local = OUT / "mali" / f"wgpu-hal-{BASE}"
        # Conservar el resto del paquete original, con sus licencias y build.rs.
        shutil.copytree(Path(tmp) / local.name, local, dirs_exist_ok=True)
        (local / SOURCE).write_bytes(replacement)
    config = OUT / "vulkan.toml"
    config.write_text(f"paths = [{json.dumps(str(local))}]\n")
    tree = subprocess.check_output([
        "cargo", "tree", "--locked", "--config", config, "-p", "casa-android",
        "--target", "aarch64-linux-android", "-i", "wgpu-hal", "--depth", "0",
    ], cwd=ROOT, text=True)
    if str(local) not in tree:
        raise RuntimeError("Cargo no está usando la corrección de Mali")
    print(tree.strip())


if __name__ == "__main__":
    main()
