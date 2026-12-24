use crate::ids::SHADOW_KIN;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shadow Kin: Flash
// At the beginning of your upkeep, each player mills three cards. You may exile a creature card from among the cards milled this way. If you do, this creature becomes a copy of that card, except it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHADOW_KIN, "Shadow Kin", "{3}{U}", &["Shapeshifter"], 2, 2)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(3),
                    }
                    .named("milled"),
                    // Rule 701.17c: the cards just milled, wherever they went.
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("milled")),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Exile,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }
                    .named("exiled"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exiled"),
                            n: 1,
                        },
                        // Rule 707.9a.
                        Effect::BecomeCopy {
                            what: Objects::This,
                            of: Objects::named("exiled"),
                            except: CopyExceptions::default(),
                            keep_this_ability: true,
                            until_end_of_turn: false,
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, each player mills three cards. You may exile a creature card from among the cards milled this way. If you do, this creature becomes a copy of that card, except it has this ability."),
        )
}
