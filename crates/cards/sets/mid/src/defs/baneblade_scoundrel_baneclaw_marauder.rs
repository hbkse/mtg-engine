use crate::ids::BANEBLADE_SCOUNDREL_BANECLAW_MARAUDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Baneblade Scoundrel: Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn.
// Daybound
// // Baneclaw Marauder: Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn.
// Whenever a creature blocking this creature dies, that creature's controller loses 1 life.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(BANEBLADE_SCOUNDREL_BANECLAW_MARAUDER, "Baneblade Scoundrel", "{3}{B}", &["Human", "Rogue", "Werewolf"], 4, 3)
    .with_ability(Ability::triggered(
        Trigger::BecomesBlocked {
            what: ObjectFilter::attached_self(),
            each_creature: false,
            by: None,
        },
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().in_combat_with_source()),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(-1),
        },
    )
    .with_text("Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn."))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(BANEBLADE_SCOUNDREL_BANECLAW_MARAUDER, "Baneclaw Marauder", "", &["Werewolf"], 5, 4)
        .with_color_indicator(&[Color::Black])
        .with_ability(Ability::triggered(
        Trigger::BecomesBlocked {
            what: ObjectFilter::attached_self(),
            each_creature: false,
            by: None,
        },
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().in_combat_with_source()),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(-1),
        },
    )
    .with_text("Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn."))
        .with_ability(Ability::triggered(
        Trigger::dies(ObjectFilter::creature().in_combat_with_source()),
        vec![],
        Effect::LoseLife {
            player: PlayerRef::ControllerOf(That::Triggering),
            amount: Amount::Fixed(1),
        },
    )
    .with_text("Whenever a creature blocking this creature dies, that creature's controller loses 1 life."))
        .with_ability(Ability::nightbound()),
    )
}
