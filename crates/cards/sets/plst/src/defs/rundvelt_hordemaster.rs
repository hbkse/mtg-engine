use crate::ids::RUNDVELT_HORDEMASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rundvelt Hordemaster: Other Goblins you control get +1/+1.
// Whenever this creature or another Goblin you control dies, exile the top card of your library. If it's a Goblin creature card, you may cast that card until the end of your next turn.
pub fn card() -> CardDefinition {
    let goblins = || ObjectFilter::permanent().subtype("Goblin").you_control();
    CardDefinition::creature(
        RUNDVELT_HORDEMASTER,
        "Rundvelt Hordemaster",
        "{1}{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::anthem(goblins().other(), 1, 1))
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent().any_of(vec![ObjectFilter::attached_self(), goblins()]),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(mtg_engine_core::card::CardType::Creature)
                            .subtype("Goblin"),
                    },
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfYourNextTurn,
                        free: false,
                        cast_only: true,
                        terms: Default::default(),
                    },
                ),
            ]),
        )
        .with_text("Whenever this creature or another Goblin you control dies, exile the top card of your library. If it's a Goblin creature card, you may cast that card until the end of your next turn."),
    )
}
