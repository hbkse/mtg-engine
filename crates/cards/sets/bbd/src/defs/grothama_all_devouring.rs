use crate::ids::GROTHAMA_ALL_DEVOURING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Grothama, All-Devouring: Other creatures have "Whenever this creature attacks, you may have it fight Grothama, All-Devouring."
// When Grothama leaves the battlefield, each player draws cards equal to the amount of damage dealt to Grothama this turn by sources they controlled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GROTHAMA_ALL_DEVOURING,
        "Grothama, All-Devouring",
        "{3}{G}{G}",
        &["Wurm"],
        10,
        8,
    )
    .legendary()
    // Rule 201.5a: "Grothama, All-Devouring" is the object that granted the
    // ability.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().other(),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Fight {
                        a: Objects::This,
                        b: Objects::Matching(ObjectFilter::permanent().granting_source()),
                    }),
                },
            )
            .with_text("Whenever this creature attacks, you may have it fight Grothama, All-Devouring."),
        ),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::IfElse {
                        condition: Box::new(Condition::SamePlayer(
                            PlayerRef::ThatPlayer,
                            PlayerRef::Controller,
                        )),
                        then: Box::new(damage_dealt_by_sources_of(Who::You)),
                        otherwise: Box::new(damage_dealt_by_sources_of(Who::Opponent)),
                    },
                }),
            },
        )
        .with_text("When Grothama leaves the battlefield, each player draws cards equal to the amount of damage dealt to Grothama this turn by sources they controlled."),
    )
}

/// "The amount of damage dealt to Grothama this turn by sources they
/// controlled", as each dealt it (rule 608.2h).
fn damage_dealt_by_sources_of(who: Who) -> Amount {
    Amount::SumEvents {
        event: EventFilter::new(EventKind::DamageDealt)
            .object(ObjectFilter::in_zone(FilterZone::Any).among(Objects::Triggering))
            .with(EventPredicate::SourceControlledThen(who)),
        window: Window::ThisTurn,
    }
}
