use crate::helpers::*;
use crate::ids::INVASION_OF_AZGOL_ASHEN_REAPER;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invasion of Azgol: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, target player sacrifices a creature or planeswalker of their choice and loses 1 life.
// // Ashen Reaper: Menace
// At the beginning of your end step, put a +1/+1 counter on this creature if a permanent was put into a graveyard from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_AZGOL_ASHEN_REAPER,
        "Invasion of Azgol",
        "{B}{R}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: creature_or_planeswalker(),
                    count: Amount::Fixed(1),
                },
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("When this Siege enters, target player sacrifices a creature or planeswalker of their choice and loses 1 life."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_AZGOL_ASHEN_REAPER,
            "Ashen Reaper",
            "",
            &["Zombie", "Elemental"],
            2,
            1,
        )
        .with_color_indicator(&[Color::Black, Color::Red])
        .with_keywords(&[Menace])
        .with_ability(
            // Not an intervening "if" (603.4): it always triggers and checks
            // as it resolves.
            Ability::triggered(
                mtg_engine_core::ability::Trigger::your_end_step(),
                vec![],
                Effect::when(
                    Condition::happened_this_turn(EventFilter::dies(ObjectFilter::permanent())),
                    plus_one_counter(mtg_engine_core::effect::Objects::This),
                ),
            )
            .with_text("At the beginning of your end step, put a +1/+1 counter on this creature if a permanent was put into a graveyard from the battlefield this turn."),
        ),
    )
}
