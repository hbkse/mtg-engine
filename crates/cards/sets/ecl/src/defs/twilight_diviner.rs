use crate::ids::TWILIGHT_DIVINER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// Twilight Diviner: When this creature enters, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// Whenever one or more other creatures you control enter, if they entered or were cast from a graveyard, create a token that's a copy of one of them. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    let from_a_graveyard = ObjectFilter::creature().any_of(vec![
        ObjectFilter::creature().events_this_turn(
            EventFilter::new(EventKind::Entered).from(FilterZone::Graveyard),
            EventRole::Object,
        ),
        ObjectFilter::creature().cast_from(FilterZone::Graveyard),
    ]);
    CardDefinition::creature(TWILIGHT_DIVINER, "Twilight Diviner", "{2}{B}", &["Elf", "Cleric"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::surveil(2)).with_text("When this creature enters, surveil 2."),
        )
        .with_ability(
            Ability::triggered_once_per_turn(
                // Rule 603.2c: the creatures that entered together from (or
                // cast from) a graveyard are "them".
                Trigger::OneOrMore(EventFilter::enters(
                    from_a_graveyard.you_control().other(),
                )),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects { add_to_chosen: false,
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::creature().among(Objects::named("them")),
                        count: Amount::Fixed(1),
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }.named("chosen"),
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::named("chosen"),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        tapped: false,
                        except: Default::default(),
},
                ]),
            )
            .with_text("Whenever one or more other creatures you control enter, if they entered or were cast from a graveyard, create a token that's a copy of one of them. This ability triggers only once each turn."),
        )
}
