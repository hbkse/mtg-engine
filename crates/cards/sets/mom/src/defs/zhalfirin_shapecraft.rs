use crate::ids::ZHALFIRIN_SHAPECRAFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Zhalfirin Shapecraft: Target creature has base power and toughness 4/3 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ZHALFIRIN_SHAPECRAFT, "Zhalfirin Shapecraft", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::set_base_power_toughness(
                Objects::Target(0),
                Amount::Fixed(4),
                Amount::Fixed(3),
                true,
            ),
            Effect::draw(1),
        ]),
    )
}
