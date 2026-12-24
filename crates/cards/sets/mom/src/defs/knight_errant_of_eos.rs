use crate::ids::KNIGHT_ERRANT_OF_EOS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Knight-Errant of Eos: Convoke
// When this creature enters, look at the top six cards of your library. You may reveal up to two creature cards with mana value X or less from among them, where X is the number of creatures that convoked this creature. Put the revealed cards into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_ERRANT_OF_EOS,
        "Knight-Errant of Eos",
        "{4}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Convoke])
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(6),
            // Rule 702.51c: every creature that convoked it, those gone
            // since included (ruling).
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .max_mana_value_amount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::CreaturesThatConvokedIt,
                }),
            min: 0,
            max: 2,
            destination: CardDestination::Hand,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top six cards of your library. You may reveal up to two creature cards with mana value X or less from among them, where X is the number of creatures that convoked this creature. Put the revealed cards into your hand, then shuffle."),
    )
}
