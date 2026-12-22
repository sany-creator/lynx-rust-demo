use lynx_host::{WindowConfig, run_window};
use lynx_renderer::{Context, Event, ListenerFlags, RendererApi};

fn main() {
    run_window(WindowConfig::default(), |api: &RendererApi, host| {
        api.create_renderer(host, |ctx, _| {
            let root = ctx.root();
            ctx.set_style(root, "align-items", "center")?;
            ctx.set_style(root, "justify-content", "center")?;

            let text = ctx.create_element("text")?;
            let label = ctx.create_raw_text("Count: 0  (+1)")?;
            ctx.set_style(text, "font-size", "32px")?;
            ctx.set_style(text, "color", "#2563eb")?;
            ctx.add_event_listener(text, "tap", ListenerFlags::BUBBLE, 1)?;
            ctx.append_child(text, label)?;
            ctx.append_child(root, text)?;
            ctx.flush()?;

            let mut count = 0;
            Ok(move |ctx: &mut Context, event: Event<'_>| {
                if let Event::Dom(_) = event {
                    count += 1;
                    ctx.set_raw_text(label, &format!("Count: {count}  (+1)"))?;
                    ctx.flush()?;
                }
                Ok(())
            })
        })
    });
}
