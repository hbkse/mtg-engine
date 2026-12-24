use crate::ids::DAWNBRINGER_CLERIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dawnbringer Cleric: When this creature enters, choose one —
// • Cure Wounds — You gain 2 life.
// • Dispel Magic — Destroy target enchantment.
// • Gentle Repose — Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNBRINGER_CLERIC,
        "Dawnbringer Cleric",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], Effect::gain_life(2)),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard().for_any_player(),
                    )],
                    Effect::exile(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    )
}
