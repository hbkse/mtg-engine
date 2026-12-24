use crate::helpers::*;
use crate::ids::VIHAAN_GOLDWAKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Vihaan, Goldwaker: Other outlaws you control have vigilance and haste. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// At the beginning of combat on your turn, you may have Treasures you control become 3/3 Construct Assassin artifact creatures in addition to their other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIHAAN_GOLDWAKER,
        "Vihaan, Goldwaker",
        "{R}{W}{B}",
        &["Dwarf", "Warlock"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::grant(outlaws_you_control().other(), Vigilance))
    .with_ability(Ability::grant(outlaws_you_control().other(), Haste))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::Optional {
                // Rule 611.2c: the Treasures you control as it resolves.
                effect: Box::new(Effect::until_end_of_turn(
                    Objects::Matching(
                        ObjectFilter::permanent().subtype("Treasure").you_control(),
                    ),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Artifact, CardType::Creature],
                        add_subtypes: strings(&["Construct", "Assassin"]),
                        set_base_pt: Some((3, 3)),
                        ..Default::default()
                    }),
                )),
            },
        )
        .with_text("At the beginning of combat on your turn, you may have Treasures you control become 3/3 Construct Assassin artifact creatures in addition to their other types until end of turn."),
    )
}
