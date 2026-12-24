use crate::helpers::*;
use crate::ids::BOREAS_CHARGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boreas Charger: Flying
// When this creature leaves the battlefield, choose an opponent who controls more lands than you. Search your library for a number of Plains cards equal to the difference, reveal those cards, put one of them onto the battlefield tapped and the rest into your hand, then shuffle.
pub fn card() -> CardDefinition {
    // Rule 107.1b: no opponent controls more lands, no difference: the
    // library is still searched and shuffled (the ruling).
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    let difference = Amount::Minus(
        Box::new(count(lands().opponent_controls())),
        Box::new(count(lands().you_control())),
    );
    let found = ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::creature(BOREAS_CHARGER, "Boreas Charger", "{2}{W}", &["Pegasus"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::seq(vec![
                    // The cards found stay revealed in the library; one of
                    // them is chosen for the battlefield, the rest go to
                    // the hand.
                    Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library().subtype("Plains"),
                        max: difference,
                        together: vec![],
                        destination: CardDestination::Stay,
                    }
                    .named("found"),
                    Effect::choose_objects(PlayerRef::Controller, found.clone(), 1)
                        .named("chosen"),
                    Effect::ReturnToHand(Objects::Matching(
                        found.other_than(Objects::named("chosen")),
                    )),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("When this creature leaves the battlefield, choose an opponent who controls more lands than you. Search your library for a number of Plains cards equal to the difference, reveal those cards, put one of them onto the battlefield tapped and the rest into your hand, then shuffle."),
        )
}
