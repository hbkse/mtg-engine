use crate::helpers::*;
use crate::ids::SEE_THE_UNWRITTEN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// See the Unwritten: Reveal the top eight cards of your library. You may put a creature card from among them onto the battlefield. Put the rest into your graveyard.
// Ferocious — If you control a creature with power 4 or greater, you may put two creature cards onto the battlefield instead of one.
pub fn card() -> CardDefinition {
    let choose = |max: u32| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(8),
        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
        min: 0,
        max,
        destination: CardDestination::Battlefield,
        rest: RestDestination::Graveyard,
        together: vec![],
    };
    CardDefinition::sorcery(SEE_THE_UNWRITTEN, "See the Unwritten", "{4}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(8)),
            }),
            Effect::if_else(ferocious(), choose(2), choose(1)),
        ]),
    )
}
