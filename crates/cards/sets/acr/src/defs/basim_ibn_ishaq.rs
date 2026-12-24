use crate::helpers::*;
use crate::ids::BASIM_IBN_ISHAQ;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Basim Ibn Ishaq: Whenever you cast a historic spell, draw a card. Basim Ibn Ishaq can't be blocked this turn. This ability triggers only once each turn. (Artifacts, legendaries, and Sagas are historic.)
// Whenever Basim Ibn Ishaq deals combat damage to a player, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BASIM_IBN_ISHAQ, "Basim Ibn Ishaq", "{U}{B}", &["Human", "Assassin"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered_once_per_turn(
                historic_spell_cast(),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::restrict(Objects::This, Restriction::CantBeBlocked),
                ]),
            )
            .with_text("Whenever you cast a historic spell, draw a card. Basim Ibn Ishaq can't be blocked this turn. This ability triggers only once each turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                plus_counter(Objects::This),
            )
            .with_text("Whenever Basim Ibn Ishaq deals combat damage to a player, put a +1/+1 counter on it."),
        )
}
