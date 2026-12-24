use crate::helpers::*;
use crate::ids::SKIRK_DRILL_SERGEANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skirk Drill Sergeant: Whenever this creature or another Goblin dies, you may pay {2}{R}. If you do, reveal the top card of your library. If it's a Goblin permanent card, put it onto the battlefield. Otherwise, put it into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRK_DRILL_SERGEANT,
        "Skirk Drill Sergeant",
        "{1}{R}",
        &["Goblin"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .any_of(vec![ObjectFilter::attached_self(), of_type("Goblin")]),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::Reveal(top()),
                    Effect::if_else(
                        Condition::Matches {
                            what: top(),
                            filter: permanent_card(FilterZone::Library).subtype("Goblin"),
                        },
                        Effect::put_onto_battlefield(top()),
                        Effect::PutIntoGraveyard(top()),
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature or another Goblin dies, you may pay {2}{R}. If you do, reveal the top card of your library. If it's a Goblin permanent card, put it onto the battlefield. Otherwise, put it into your graveyard."),
    )
}

fn top() -> Objects {
    Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    }
}
