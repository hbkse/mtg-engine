use crate::helpers::{activated, mana, token};
use crate::ids::NAJEELA_THE_BLADE_BLOSSOM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Najeela, the Blade-Blossom: Whenever a Warrior attacks, you may have its controller create a 1/1 white Warrior creature token that's tapped and attacking.
// {W}{U}{B}{R}{G}: Untap all attacking creatures. They gain trample, lifelink, and haste until end of turn. After this phase, there is an additional combat phase. Activate only during combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAJEELA_THE_BLADE_BLOSSOM,
        "Najeela, the Blade-Blossom",
        "{2}{R}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::permanent().subtype("Warrior")),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::create_tokens_for(
                        PlayerRef::ControllerOf(That::Triggering),
                        token("bbd", token_ids::WARRIOR_1_1_WHITE),
                        Amount::Fixed(1),
                    )
                    .tokens_tapped()
                    .named("created"),
                    // Rule 508.4: its controller chooses what it's attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                ])),
            },
        )
        .with_text("Whenever a Warrior attacks, you may have its controller create a 1/1 white Warrior creature token that's tapped and attacking."),
    )
    .with_ability(
        activated(
            vec![mana("{W}{U}{B}{R}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::call(
                    "them",
                    Objects::Matching(ObjectFilter::creature().attacking()),
                ),
                Effect::Untap(Objects::named("them")),
                Effect::gain_keyword(Objects::named("them"), Keyword::Trample),
                Effect::gain_keyword(Objects::named("them"), Keyword::Lifelink),
                Effect::gain_keyword(Objects::named("them"), Keyword::Haste),
                Effect::additional_combat_phase(),
            ]),
            false,
            false,
            Some(Condition::DuringCombat {
                before_blockers: false,
            }),
        )
        .with_text("{W}{U}{B}{R}{G}: Untap all attacking creatures. They gain trample, lifelink, and haste until end of turn. After this phase, there is an additional combat phase. Activate only during combat."),
    )
}
