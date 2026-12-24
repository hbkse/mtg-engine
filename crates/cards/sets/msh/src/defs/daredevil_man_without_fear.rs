use crate::helpers::*;
use crate::ids::DAREDEVIL_MAN_WITHOUT_FEAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Daredevil, Man Without Fear: Vigilance, haste
// Radar Sense — You may look at the top card of your library any time.
// Whenever you attack, you may exile the top card of your library. If that card is a Hero card, Daredevil gets +2/+1 until end of turn. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAREDEVIL_MAN_WITHOUT_FEAR,
        "Daredevil, Man Without Fear",
        "{2}{R}{W}",
        &["Human", "Hero"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: count(
                                ObjectFilter::card_in_exile()
                                    .among(Objects::named("exiled"))
                                    .subtype("Hero"),
                            ),
                            n: 1,
                        },
                        Effect::pump_self(2, 1),
                    ),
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
        .with_text("Whenever you attack, you may exile the top card of your library. If that card is a Hero card, Daredevil gets +2/+1 until end of turn. You may play that card this turn."),
    )
}
