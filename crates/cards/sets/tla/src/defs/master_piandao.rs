use crate::helpers::strings;
use crate::ids::MASTER_PIANDAO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Master Piandao: First strike
// Whenever Master Piandao attacks, look at the top four cards of your library. You may reveal an Ally, Equipment, or Lesson card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_PIANDAO,
        "Master Piandao",
        "{4}{W}",
        &["Human", "Warrior", "Ally"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::when_attacks(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library().with(Predicate::Subtype(strings(&[
                "Ally",
                "Equipment",
                "Lesson",
            ]))),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("Whenever Master Piandao attacks, look at the top four cards of your library. You may reveal an Ally, Equipment, or Lesson card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
