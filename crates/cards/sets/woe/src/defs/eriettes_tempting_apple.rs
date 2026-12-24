use crate::helpers::*;
use crate::ids::ERIETTES_TEMPTING_APPLE;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Eriette's Tempting Apple: When Eriette's Tempting Apple enters, gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn.
// {2}, {T}, Sacrifice Eriette's Tempting Apple: You gain 3 life.
// {2}, {T}, Sacrifice Eriette's Tempting Apple: Target opponent loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ERIETTES_TEMPTING_APPLE, "Eriette's Tempting Apple", "{4}")
        .legendary()
        .with_subtypes(&["Food"])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Haste),
                ]),
            )
            .with_text("When Eriette's Tempting Apple enters, gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("{2}, {T}, Sacrifice Eriette's Tempting Apple: You gain 3 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::opponent()],
                lose(3, PlayerRef::Target(0)),
            )
            .with_text("{2}, {T}, Sacrifice Eriette's Tempting Apple: Target opponent loses 3 life."),
        )
}
