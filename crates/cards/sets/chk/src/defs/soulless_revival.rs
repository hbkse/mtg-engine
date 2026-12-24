use crate::helpers::*;
use crate::ids::SOULLESS_REVIVAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Soulless Revival: Return target creature card from your graveyard to your hand.
// Splice onto Arcane {1}{B} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOULLESS_REVIVAL, "Soulless Revival", "{1}{B}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{1}{B}"))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
