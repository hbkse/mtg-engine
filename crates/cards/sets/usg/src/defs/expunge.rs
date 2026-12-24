use crate::ids::EXPUNGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Expunge: Destroy target nonartifact, nonblack creature. It can't be regenerated.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXPUNGE, "Expunge", "{2}{B}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_type(CardType::Artifact)
                    .not_color(Color::Black),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
}
