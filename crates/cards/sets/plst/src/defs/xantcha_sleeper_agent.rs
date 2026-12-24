use crate::helpers::*;
use crate::ids::XANTCHA_SLEEPER_AGENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Xantcha, Sleeper Agent: Xantcha enters under the control of an opponent of your choice.
// Xantcha attacks each combat if able and can't attack its owner or planeswalkers its owner controls.
// {3}: Xantcha's controller loses 2 life and you draw a card. Any player may activate this ability.
pub fn card() -> CardDefinition {
    let xantcha = That::Called("xantcha".into());
    CardDefinition::creature(XANTCHA_SLEEPER_AGENT, "Xantcha, Sleeper Agent", "{1}{B}{R}", &["Phyrexian", "Minion"], 5, 5)
        .legendary()
        // Rules 614.1c / 614.12 / 110.2: chosen as it enters, and it enters
        // under that opponent's control.
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::Static(StaticAbility::EntersUnderChosenPlayersControl))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        // Its owner is its controller, whom it can't attack anyway (508.1b),
        // or, with two players, its controller's opponent.
        .with_ability(self_static(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().owned_by(ControllerFilter::Opponent),
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::cant_attack_player_or_planeswalkers(Who::Opponent),
            },
        ))
        .with_ability(
            // Rule 602.1b: any player may activate it; "you" is whoever did.
            Ability::Activated(ActivatedAbility {
                activator: Activator::AnyPlayer,
                ..ActivatedAbility::new(
                    vec![mana("{3}")],
                    vec![],
                    Effect::seq(vec![
                        Effect::call("xantcha", Objects::This),
                        lose(2, PlayerRef::ControllerOf(xantcha)),
                        Effect::draw(1),
                    ]),
                )
            })
            .with_text("{3}: Xantcha's controller loses 2 life and you draw a card. Any player may activate this ability."),
        )
}
