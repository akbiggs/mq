use macroquad::prelude::*;
use mlua::prelude::*;

fn lua_clr(_: &Lua, r: f32) -> LuaResult<()> {
    clear_background(Color {
        r: r,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    });
    Ok(())
}

#[macroquad::main("Camera")]
async fn main() -> LuaResult<()> {
    let lua = Lua::new();

    lua.globals().set("clr", lua.create_function(lua_clr)?)?;

    loop {
        let code = "clr(0)";
        lua.load(code).exec()?;

        // Render some primitives in camera space

        set_camera(&Camera2D {
            zoom: vec2(1., screen_width() / screen_height()),
            ..Default::default()
        });
        draw_line(-0.4, 0.4, -0.8, 0.9, 0.05, BLUE);
        draw_rectangle(-0.3, 0.3, 0.2, 0.2, GREEN);
        draw_circle(0., 0., 0.1, YELLOW);

        // Back to screen space, render some text

        set_default_camera();
        draw_text("HELLO", 30.0, 200.0, 30.0, BLACK);

        next_frame().await
    }
}
