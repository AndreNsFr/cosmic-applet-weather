#!/usr/bin/env bash
# install-cosmic-weather-applet.sh
# Execute na raiz do workspace cosmic-applets (após build bem-sucedido)

set -euo pipefail

APPLET_NAME="cosmic-applet-weather"
BINARY_PATH="target/release/${APPLET_NAME}"
DESKTOP_SRC="${APPLET_NAME}/data/com.github.usuario.cosmic-applet-weather.desktop"
DESKTOP_DEST="${HOME}/.local/share/applications/com.github.usuario.cosmic-applet-weather.desktop"
BIN_DEST="${HOME}/.local/bin/${APPLET_NAME}"

echo "=== Instalando ${APPLET_NAME} ==="

# Verifica se o binário existe
if [[ ! -f "${BINARY_PATH}" ]]; then
    echo "ERRO: Binário não encontrado em ${BINARY_PATH}"
    echo "Execute 'cargo build --release -p ${APPLET_NAME}' primeiro"
    exit 1
fi

# Cria diretórios
mkdir -p ~/.local/bin ~/.local/share/applications

# Instala binário
echo "Instalando binário em ${BIN_DEST}..."
cp "${BINARY_PATH}" "${BIN_DEST}"
chmod +x "${BIN_DEST}"

# Instala .desktop
echo "Instalando .desktop em ${DESKTOP_DEST}..."
cp "${DESKTOP_SRC}" "${DESKTOP_DEST}"

# Atualiza banco de dados de aplicações (opcional)
if command -v update-desktop-database &>/dev/null; then
    update-desktop-database ~/.local/share/applications &>/dev/null || true
fi

# Reinicia painel COSMIC
echo "Reiniciando painel COSMIC..."
pkill cosmic-panel 2>/dev/null || true
sleep 1
cosmic-panel &

echo ""
echo "=== Instalação concluída! ==="
echo ""
echo "Próximos passos:"
echo "1. Botão direito no painel superior → Add Applets"
echo "2. Procure 'Weather' ou 'Clima' e clique para adicionar"
echo "3. Botão direito no applet → Preferences para configurar"
echo ""
echo "Para desinstalar:"
echo "  rm ~/.local/bin/${APPLET_NAME} ~/.local/share/applications/com.github.usuario.cosmic-applet-weather.desktop"
echo "  pkill cosmic-panel && cosmic-panel &"