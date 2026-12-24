use crate::ids::DARK_WITHERING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dark Withering: Destroy target nonblack creature.
// Madness {B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARK_WITHERING, "Dark Withering", "{4}{B}{B}")
        .with_ability(Ability::madness("{B}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
