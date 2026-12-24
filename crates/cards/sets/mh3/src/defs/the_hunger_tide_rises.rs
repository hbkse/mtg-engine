use crate::helpers::*;
use crate::ids::THE_HUNGER_TIDE_RISES;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Hunger Tide Rises: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III — Create a 1/1 black and green Insect creature token.
// IV — Sacrifice any number of creatures. Search your library and/or graveyard for a creature card with mana value less than or equal to the number of creatures sacrificed this way and put it onto the battlefield. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_HUNGER_TIDE_RISES, "The Hunger Tide Rises", "{2}{G}")
        .with_ability(
            Ability::chapter(
                &[1, 2, 3],
                vec![],
                Effect::create_tokens(token("mh3", token_ids::INSECT_1_1_BLACK_GREEN), 1),
            )
            .with_text("I, II, III — Create a 1/1 black and green Insect creature token."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                Effect::seq(vec![
                    Effect::choose_any_number(PlayerRef::Controller, creatures_you_control())
                        .named("chosen"),
                    Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
                    Effect::search_and_or(
                        vec![CardSource::Library, CardSource::Graveyard],
                        |from| Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from,
                            filter: ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature)
                                .max_mana_value_amount(Amount::named("sacrificed")),
                            min: 0,
                            max: 1,
                            destination: CardDestination::Battlefield,
                            rest: RestDestination::ShuffleLibrary,
                            together: vec![],
                        },
                    ),
                ]),
            )
            .with_text("IV — Sacrifice any number of creatures. Search your library and/or graveyard for a creature card with mana value less than or equal to the number of creatures sacrificed this way and put it onto the battlefield. If you search your library this way, shuffle."),
        )
}
