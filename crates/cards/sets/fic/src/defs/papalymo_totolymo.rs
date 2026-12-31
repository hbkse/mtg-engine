use crate::helpers::*;
use crate::ids::PAPALYMO_TOTOLYMO;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Papalymo Totolymo: Whenever you cast a noncreature spell, Papalymo Totolymo deals 1 damage to each opponent and you gain 1 life.
// {4}, {T}, Sacrifice Papalymo Totolymo: Each opponent who lost life this turn sacrifices a creature with the greatest power among creatures they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PAPALYMO_TOTOLYMO, "Papalymo Totolymo", "{W}{B}", &["Dwarf", "Wizard"], 1, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(noncreature_spell()),
                vec![],
                ping_each_opponent_and_gain(),
            )
            .with_text("Whenever you cast a noncreature spell, Papalymo Totolymo deals 1 damage to each opponent and you gain 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::LifeLost)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisTurn,
                        },
                        Effect::PlayerSacrifices {
                            player: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::creature().greatest_power_among_its_controllers(),
                            count: Amount::Fixed(1),
                        },
                    )),
                },
            )
            .with_text("{4}, {T}, Sacrifice Papalymo Totolymo: Each opponent who lost life this turn sacrifices a creature with the greatest power among creatures they control."),
        )
}
