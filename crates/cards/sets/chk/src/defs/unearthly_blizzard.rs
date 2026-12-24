use crate::ids::UNEARTHLY_BLIZZARD;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Unearthly Blizzard: Up to three target creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNEARTHLY_BLIZZARD, "Unearthly Blizzard", "{2}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
        )
}
