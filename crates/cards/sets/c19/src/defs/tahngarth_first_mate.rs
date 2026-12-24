use crate::ids::TAHNGARTH_FIRST_MATE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tahngarth, First Mate: Tahngarth can't be blocked by more than one creature.
// Whenever an opponent attacks with one or more creatures, if Tahngarth is tapped, you may have that opponent gain control of Tahngarth until end of combat. If you do, choose a player or planeswalker that opponent is attacking. Tahngarth is attacking that player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAHNGARTH_FIRST_MATE,
        "Tahngarth, First Mate",
        "{2}{R}{G}",
        &["Minotaur", "Warrior"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::attack(Who::Opponent, 1),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().tapped(true),
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::UntilEndOfCombat(Box::new(Effect::GainControl {
                        what: Objects::This,
                        player: PlayerRef::ActivePlayer,
                        until_end_of_turn: true,
                    })),
                    // Rule 508.4: never declared as an attacker. Only the
                    // attacking player's creatures attack.
                    Effect::PutIntoCombatAttackingSameAsOneOf {
                        what: Objects::This,
                        attackers: Objects::Matching(ObjectFilter::creature().attacking()),
                    },
                ])),
            },
        )
        .with_text("Whenever an opponent attacks with one or more creatures, if Tahngarth is tapped, you may have that opponent gain control of Tahngarth until end of combat. If you do, choose a player or planeswalker that opponent is attacking. Tahngarth is attacking that player or planeswalker."),
    )
}
