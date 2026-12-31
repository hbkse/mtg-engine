use crate::helpers::this_or;
use crate::ids::BLOOMVINE_REGENT_CLAIM_TERRITORY;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bloomvine Regent: Flying
// Whenever this creature or another Dragon you control enters, you gain 3 life.
// // Claim Territory: Search your library for up to two basic Forest cards, reveal them, put one onto the battlefield tapped and the other into your hand, then shuffle. (Also shuffle this card.)
pub fn card() -> CardDefinition {
    // The cards found stay revealed in the library; one of them is chosen
    // for the battlefield, the other goes to the hand (as Cultivate).
    let found = ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::creature(
        BLOOMVINE_REGENT_CLAIM_TERRITORY,
        "Bloomvine Regent",
        "{3}{G}{G}",
        &["Dragon"],
        4,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(
                ObjectFilter::permanent().subtype("Dragon").you_control(),
            )),
            vec![],
            Effect::gain_life(3),
        )
        .with_text("Whenever this creature or another Dragon you control enters, you gain 3 life."),
    )
    .with_omen(
        CardDefinition::sorcery(
            BLOOMVINE_REGENT_CLAIM_TERRITORY,
            "Claim Territory",
            "{2}{G}",
        )
        .with_subtypes(&["Omen"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::basic_land_card_in_library().subtype("Forest"),
                    max: Amount::Fixed(2),
                    together: vec![],
                    destination: CardDestination::Stay,
                }
                .named("found"),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: found.clone(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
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
        ),
    )
}
