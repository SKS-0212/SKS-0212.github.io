/// The line drawn desktop window scene for apps. It shares the `pad-scene`
/// classes with the controller, so the page script types the name and loops it
/// the same way.
pub(super) fn render_app_scene(attrs: &str) -> String {
    format!(
        r##"<svg class="pad-scene app-scene" viewBox="0 0 320 200" aria-hidden="true" data-scene="app" data-label="Desktop app" {attrs}>
            <g class="pad-name"></g>
            <rect class="pad-bar" x="119" y="84" width="82" height="3"/>
            <text class="pad-sub" x="160" y="106" text-anchor="middle"></text>
            <g class="pad">
                <rect class="ln" x="70" y="46" width="180" height="124" rx="8"/>
                <path class="ln" d="M70 64H250"/>
                <rect class="app-icon" x="78" y="51" width="8" height="8" rx="2"/>
                <path class="ln-dim" d="M206 55H214"/>
                <rect class="ln-dim" x="220" y="51" width="8" height="8"/>
                <path class="ln-dim" d="M234 51L242 59M242 51L234 59"/>
                <rect class="ln-dim" x="82" y="73" width="156" height="19" rx="4"/>
                <circle class="ln-dim" cx="92" cy="82" r="3.5"/>
                <path class="ln-dim" d="M95 85L98 88"/>
                <rect class="app-key" x="105" y="79" width="6" height="7" style="--i:0"/>
                <rect class="app-key" x="114" y="79" width="6" height="7" style="--i:1"/>
                <rect class="app-key" x="123" y="79" width="6" height="7" style="--i:2"/>
                <rect class="app-key" x="132" y="79" width="6" height="7" style="--i:3"/>
                <rect class="app-key" x="141" y="79" width="6" height="7" style="--i:4"/>
                <rect class="app-caret" x="150" y="77" width="2" height="11"/>
                <rect class="app-select" x="82" y="100" width="156" height="14" rx="3"/>
                <g class="app-row" style="--i:0">
                    <rect class="ln-dim" x="87" y="103" width="8" height="8" rx="2"/>
                    <path class="ln" d="M102 107H168"/>
                    <path class="ln-dim" d="M206 107H232"/>
                </g>
                <g class="app-row" style="--i:1">
                    <rect class="ln-dim" x="87" y="121" width="8" height="8" rx="2"/>
                    <path class="ln" d="M102 125H186"/>
                    <path class="ln-dim" d="M214 125H232"/>
                </g>
                <g class="app-row" style="--i:2">
                    <rect class="ln-dim" x="87" y="139" width="8" height="8" rx="2"/>
                    <path class="ln" d="M102 143H152"/>
                    <path class="ln-dim" d="M200 143H232"/>
                </g>
                <path class="ln-dim" d="M82 160H122M130 160H150"/>
                <circle class="pad-ripple" cx="160" cy="125" r="10"/>
                <rect class="pad-spark sp-a" x="160" y="123" width="4" height="4" style="--dx:-52px;--dy:-26px"/>
                <rect class="pad-spark sp-b" x="160" y="123" width="4" height="4" style="--dx:52px;--dy:-24px"/>
                <rect class="pad-spark sp-b" x="160" y="123" width="4" height="4" style="--dx:-58px;--dy:20px"/>
                <rect class="pad-spark sp-a" x="160" y="123" width="4" height="4" style="--dx:56px;--dy:22px"/>
            </g>
            <rect class="pad-flash" x="0" y="0" width="320" height="200"/>
        </svg>"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scene_has_the_parts_the_page_script_fills_in() {
        let html = render_app_scene("hidden");

        for part in ["pad-name", "pad-bar", "pad-sub", r#"data-scene="app""#] {
            assert!(html.contains(part), "missing {part}");
        }

        assert!(html.contains("hidden"));
    }
}
