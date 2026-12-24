use crate::ids::HUGS_GRISLY_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef, Quantity};

// Hugs, Grisly Guardian: Trample
// When Hugs enters, exile the top X cards of your library. Until the end of your next turn, you may play those cards.
// You may play an additional land on each of your turns.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUGS_GRISLY_GUARDIAN,
        "Hugs, Grisly Guardian",
        "{X}{R}{R}{G}{G}",
        &["Badger", "Warrior"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::ValueOfX,
                    }),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("When Hugs enters, exile the top X cards of your library. Until the end of your next turn, you may play those cards."),
    )
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
}
