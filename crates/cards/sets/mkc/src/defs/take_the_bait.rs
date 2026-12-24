use crate::helpers::*;
use crate::ids::TAKE_THE_BAIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageShield, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Take the Bait: Cast this spell only during combat on an opponent's turn.
// Prevent all combat damage that would be dealt to you and planeswalkers you control this turn. Untap all attacking creatures and goad them. After this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    let attackers = || Objects::Matching(ObjectFilter::creature().attacking());
    CardDefinition::instant(TAKE_THE_BAIT, "Take the Bait", "{2}{R}{W}")
        .with_ability(Ability::CastOnly(Condition::All(vec![
            Condition::Not(Box::new(Condition::YourTurn)),
            Condition::DuringCombat {
                before_blockers: false,
            },
        ])))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 611.2c: planeswalkers that arrive later too.
                DamageShield::to(DamageTo::Several(vec![
                    DamageTo::Players(PlayerRef::Controller),
                    DamageTo::Each(planeswalkers_you_control()),
                ]))
                .combat()
                .effect(),
                Effect::Untap(attackers()),
                Effect::goad(attackers()),
                Effect::additional_combat_phase(),
            ]),
        )
}
