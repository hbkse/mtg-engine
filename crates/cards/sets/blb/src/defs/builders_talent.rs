use crate::helpers::*;
use crate::ids::BUILDERS_TALENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Builder's Talent: (Gain the next level as a sorcery to add its ability.)
// When this Class enters, create a 0/4 white Wall creature token with defender.
// {W}: Level 2
// Whenever one or more noncreature, nonland permanents you control enter, put a +1/+1 counter on target creature you control.
// {4}{W}: Level 3
// When this Class becomes level 3, return target noncreature, nonland permanent card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::class(BUILDERS_TALENT, "Builder's Talent", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("blb", token_ids::WALL_0_4_WHITE_DEFENDER), 1),
            )
            .with_text("When this Class enters, create a 0/4 white Wall creature token with defender."),
        )
        .class_level(
            2,
            "{W}",
            vec![
                Ability::triggered(
                    Trigger::OneOrMore(
                        EventFilter::new(EventKind::Entered).object(
                            ObjectFilter::permanent()
                                .you_control()
                                .not_type(CardType::Creature)
                                .not_type(CardType::Land),
                        ),
                    ),
                    vec![TargetSpec::creature().you_control()],
                    plus_one_counter(Objects::Target(0)),
                )
                .with_text("Whenever one or more noncreature, nonland permanents you control enter, put a +1/+1 counter on target creature you control."),
            ],
        )
        .class_level(
            3,
            "{4}{W}",
            vec![
                Ability::triggered(
                    Trigger::this_class_becomes_level(3),
                    vec![TargetSpec::object(
                        // "Noncreature, nonland permanent card": an
                        // artifact creature or artifact land card isn't one.
                        permanent_card(FilterZone::Graveyard)
                            .you_own()
                            .not_type(CardType::Creature)
                            .not_type(CardType::Land),
                    )],
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                )
                .with_text("When this Class becomes level 3, return target noncreature, nonland permanent card from your graveyard to the battlefield."),
            ],
        )
}
