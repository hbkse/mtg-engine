use crate::ids::CONTACT_OTHER_PLANE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Contact Other Plane: Roll a d20.
// 1—9 | Draw two cards.
// 10—19 | Scry 2, then draw two cards.
// 20 | Scry 3, then draw three cards.
pub fn card() -> CardDefinition {
    // Rules 706.1 / 706.3a.
    CardDefinition::instant(CONTACT_OTHER_PLANE, "Contact Other Plane", "{3}{U}").spell(
        vec![],
        Effect::roll_die(
            20,
            vec![
                (1, 9, Effect::draw(2)),
                (10, 19, Effect::seq(vec![Effect::scry(2), Effect::draw(2)])),
                (20, 20, Effect::seq(vec![Effect::scry(3), Effect::draw(3)])),
            ],
        ),
    )
}
