use crate::ids::SUPERIOR_FOES_OF_SPIDER_MAN;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Superior Foes of Spider-Man: Trample
// Whenever you cast a spell with mana value 4 or greater, you may exile the top card of your library. If you do, you may play that card until you exile another card with this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUPERIOR_FOES_OF_SPIDER_MAN,
        "Superior Foes of Spider-Man",
        "{2}{R}",
        &["Human", "Rogue", "Villain"],
        3,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(4)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ExileWithSource(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    // Rules 611.2a, 607.2a: until its linked ability exiles
                    // another card with it.
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::UntilSourceExilesAnother,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ])),
            },
        )
        .with_text("Whenever you cast a spell with mana value 4 or greater, you may exile the top card of your library. If you do, you may play that card until you exile another card with this creature."),
    )
}
