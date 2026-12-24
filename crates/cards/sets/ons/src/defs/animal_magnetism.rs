use crate::ids::ANIMAL_MAGNETISM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Animal Magnetism: Reveal the top five cards of your library. An opponent chooses a creature card from among them. Put that card onto the battlefield and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANIMAL_MAGNETISM, "Animal Magnetism", "{4}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::reveal_top(Amount::Fixed(5)).named("revealed"),
            Effect::choose_objects(
                PlayerRef::EachOpponent,
                revealed().with_type(CardType::Creature),
                1,
            )
            .named("chosen"),
            Effect::put_onto_battlefield(Objects::named("chosen")),
            Effect::PutIntoGraveyard(Objects::Matching(revealed())),
        ]),
    )
}

fn revealed() -> ObjectFilter {
    ObjectFilter::card_in_library().among(Objects::named("revealed"))
}
