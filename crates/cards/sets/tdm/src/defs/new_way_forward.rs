use crate::ids::NEW_WAY_FORWARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// New Way Forward: The next time a source of your choice would deal damage to you this turn, prevent that damage. When damage is prevented this way, New Way Forward deals that much damage to that source's controller and you draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NEW_WAY_FORWARD, "New Way Forward", "{2}{U}{R}{W}").spell(
        vec![],
        // Rule 615.5. Rule 603.12: "when damage is prevented this way" is a
        // reflexive triggered ability, which keeps both.
        DamageShield::to(DamageTo::Players(PlayerRef::Controller))
            .next_time()
            .then(Effect::ReflexiveTrigger {
                targets: vec![],
                effect: Box::new(Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                        amount: Amount::EventAmount,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::EventAmount,
                    },
                ])),
            })
            .from_chosen_source(ObjectFilter::permanent()),
    )
}
