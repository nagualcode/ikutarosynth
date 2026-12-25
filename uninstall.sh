#!/bin/bash
# Ikutaro Synth · macOS uninstaller. A long release.
rm -rf "$HOME/Library/Audio/Plug-Ins/Components/Ikutaro Synth.component" \
       "$HOME/Library/Audio/Plug-Ins/VST3/Ikutaro Synth.vst3" \
       "$HOME/Library/Audio/Plug-Ins/CLAP/Ikutaro Synth.clap"
killall -9 AudioComponentRegistrar 2>/dev/null || true
echo "Ikutaro Synth is gone. The reverb will take a moment. Your own sounds stay where they are:"
echo "  ~/Library/Audio/Presets/Jardim Sonoro/Ikutaro Synth"
