use crate::ids::VIRTUE_OF_COURAGE_EMBERETH_BLAZE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Virtue of Courage: Whenever a source you control deals noncombat damage to an opponent, you may exile that many cards from the top of your library. You may play those cards this turn.
// // Embereth Blaze: Embereth Blaze deals 2 damage to any target. (Then exile this card. You may cast the enchantment later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        VIRTUE_OF_COURAGE_EMBERETH_BLAZE,
        "Virtue of Courage",
        "{3}{R}{R}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any).you_control(),
                Some(false),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::EventAmount),
                    }).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ])),
            },
        )
        .with_text("Whenever a source you control deals noncombat damage to an opponent, you may exile that many cards from the top of your library. You may play those cards this turn."),
    )
    .with_adventure(
        CardDefinition::instant(VIRTUE_OF_COURAGE_EMBERETH_BLAZE, "Embereth Blaze", "{1}{R}")
            .with_subtypes(&["Adventure"])
            .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0)),
    )
}
