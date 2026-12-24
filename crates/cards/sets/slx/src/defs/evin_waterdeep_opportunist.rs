use crate::helpers::*;
use crate::ids::EVIN_WATERDEEP_OPPORTUNIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Evin, Waterdeep Opportunist: Menace
// Ward—Sacrifice a creature.
// Evin gets +2/+0 for each Treasure you control.
// Whenever one or more players sacrifice one or more creatures, you create a tapped Treasure token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EVIN_WATERDEEP_OPPORTUNIST, "Evin, Waterdeep Opportunist", "{3}{B}", &["Human", "Rogue"], 2, 4)
        .legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::ward_with(
            ResolutionCost::Sacrifice { filter: ObjectFilter::creature() },
            "Sacrifice a creature.",
        ))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Scaled(
                Box::new(count(ObjectFilter::permanent().you_control().subtype("Treasure"))),
                2,
            ),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::new(EventKind::Sacrificed).object(ObjectFilter::creature())),
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("afr", token_ids::TREASURE)),
                    count: Amount::Fixed(1),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .triggers_only_once_each_turn()
            .with_text("Whenever one or more players sacrifice one or more creatures, you create a tapped Treasure token. This ability triggers only once each turn."),
        )
}
