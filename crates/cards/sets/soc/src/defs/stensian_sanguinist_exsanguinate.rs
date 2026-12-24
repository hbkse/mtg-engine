use crate::ids::STENSIAN_SANGUINIST_EXSANGUINATE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Stensian Sanguinist: Whenever you attack, target creature gains deathtouch until end of turn. Whenever that creature deals combat damage to a player this combat, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Exsanguinate: Each opponent loses X life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    // "That creature" is fixed as the delayed trigger is created (603.7c).
    let that_creature = || ObjectFilter::creature().with(Predicate::IsTarget(0));
    CardDefinition::creature(STENSIAN_SANGUINIST_EXSANGUINATE, "Stensian Sanguinist", "{1}{B}", &["Vampire", "Cleric"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                    // Rules 510.1 / 506.4: "this combat". Only an attacking
                    // creature deals combat damage to a player, and once it
                    // stops attacking it won't deal any more this combat.
                    Effect::delayed(
                        DelayedAt::whenever_for_as_long_as(
                            Trigger::deals_damage(
                                that_creature(),
                                Some(true),
                                DamageRecipient::Player(Who::Any),
                            ),
                            ForAsLongAs::Matches {
                                what: Objects::Target(0),
                                filter: ObjectFilter::creature().attacking(),
                            },
                        ),
                        Effect::BecomePrepared(Objects::This),
                    ),
                ]),
            )
            .with_text("Whenever you attack, target creature gains deathtouch until end of turn. Whenever that creature deals combat damage to a player this combat, this creature becomes prepared."),
        )
        .with_prepare_spell(CardDefinition::sorcery(STENSIAN_SANGUINIST_EXSANGUINATE, "Exsanguinate", "{X}{B}{B}").spell(
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::X,
                }
                .named("life"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("life"),
                },
            ]),
        ))
}
