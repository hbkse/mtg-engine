use crate::helpers::*;
use crate::ids::INCINERATOR_OF_THE_GUILTY;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Trample},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};

// Incinerator of the Guilty: Flying, trample
// Whenever this creature deals combat damage to a player, you may collect evidence X. When you do, this creature deals X damage to each creature and planeswalker that player controls. (To collect evidence X, exile cards with total mana value X or greater from your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INCINERATOR_OF_THE_GUILTY,
        "Incinerator of the Guilty",
        "{4}{R}{R}",
        &["Dragon"],
        6,
        6,
    )
    .with_keywords(&[Flying, Trample])
    .with_ability(
        // Rules 107.3 / 701.59a: X is chosen as the evidence is collected.
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::may_collect_evidence_x(Effect::ReflexiveTrigger {
                targets: vec![],
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(creature_or_planeswalker().triggering_player_controls()),
                    amount: Amount::X,
                }),
            }),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may collect evidence X. When you do, this creature deals X damage to each creature and planeswalker that player controls."),
    )
}
