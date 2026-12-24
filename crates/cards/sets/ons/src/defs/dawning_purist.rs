use crate::helpers::*;
use crate::ids::DAWNING_PURIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dawning Purist: Whenever this creature deals combat damage to a player, you may destroy target enchantment that player controls.
// Morph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNING_PURIST,
        "Dawning Purist",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .triggering_player_controls(),
            )],
            may(Effect::Destroy(Objects::Target(0))),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may destroy target enchantment that player controls."),
    )
    .with_ability(Ability::morph("{1}{W}"))
}
