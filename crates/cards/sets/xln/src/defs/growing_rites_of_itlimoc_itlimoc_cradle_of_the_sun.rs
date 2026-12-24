use crate::helpers::*;
use crate::ids::GROWING_RITES_OF_ITLIMOC_ITLIMOC_CRADLE_OF_THE_SUN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, ManaProduce, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Growing Rites of Itlimoc: When Growing Rites of Itlimoc enters, look at the top four cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
// At the beginning of your end step, if you control four or more creatures, transform Growing Rites of Itlimoc.
// // Itlimoc, Cradle of the Sun: (Transforms from Growing Rites of Itlimoc.)
// {T}: Add {G}.
// {T}: Add {G} for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        GROWING_RITES_OF_ITLIMOC_ITLIMOC_CRADLE_OF_THE_SUN,
        "Growing Rites of Itlimoc",
        "{2}{G}",
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            together: vec![],
        })
        .with_text("When Growing Rites of Itlimoc enters, look at the top four cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(ObjectFilter::creature(), 4),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your end step, if you control four or more creatures, transform Growing Rites of Itlimoc."),
    )
    .with_back_face(
        CardDefinition::land(
            GROWING_RITES_OF_ITLIMOC_ITLIMOC_CRADLE_OF_THE_SUN,
            "Itlimoc, Cradle of the Sun",
        )
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Per {
            mana: ManaType::Green,
            filter: creatures_you_control(),
        }))),
    )
}
