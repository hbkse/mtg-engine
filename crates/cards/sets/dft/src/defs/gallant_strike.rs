use crate::ids::GALLANT_STRIKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gallant Strike: Destroy target creature with toughness 4 or greater.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GALLANT_STRIKE, "Gallant Strike", "{1}{W}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().min_toughness(4),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{2}"))
}
