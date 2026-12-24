use crate::ids::VANISH_INTO_MEMORY;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vanish into Memory: Exile target creature. You draw cards equal to that creature's power. At the beginning of your next upkeep, return that card to the battlefield under its owner's control. If you do, discard cards equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VANISH_INTO_MEMORY, "Vanish into Memory", "{2}{W}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 608.2h: its power as it last existed.
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
            Effect::exile(Objects::Target(0)),
            // Rule 603.7: the exiled card rides as target 0 for the delayed
            // trigger.
            Effect::delayed(
                DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }
                    .named("entered"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("entered"),
                            filter: ObjectFilter::creature(),
                        },
                        Effect::Discard {
                            player: PlayerRef::Controller,
                            count: Some(Amount::Quantity {
                                of: Objects::named("entered"),
                                what: Quantity::Toughness,
                            }),
                        },
                    ),
                ]),
            ),
        ]),
    )
}
