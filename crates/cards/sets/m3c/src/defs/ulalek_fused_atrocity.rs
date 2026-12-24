use crate::helpers::*;
use crate::ids::ULALEK_FUSED_ATROCITY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Ulalek, Fused Atrocity: Devoid (This card has no color.)
// Whenever you cast an Eldrazi spell, you may pay {C}{C}. If you do, copy all spells you control, then copy all other activated and triggered abilities you control. You may choose new targets for the copies. (Mana abilities can't be copied.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULALEK_FUSED_ATROCITY,
        "Ulalek, Fused Atrocity",
        "{C/W}{C/U}{C/B}{C/R}{C/G}",
        &["Eldrazi"],
        2,
        5,
    )
    .legendary()
    .devoid()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().subtype("Eldrazi")),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: ManaCost::parse("{C}{C}").unwrap(),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::copy_spells(Objects::Matching(ObjectFilter::spell().you_control())),
                    Effect::ForEachObject {
                        what: Objects::OnStack {
                            spells: None,
                            abilities: Some(Who::You),
                        },
                        effect: Box::new(Effect::CopyAbility {
                            target: Objects::Affected,
                        }),
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast an Eldrazi spell, you may pay {C}{C}. If you do, copy all spells you control, then copy all other activated and triggered abilities you control. You may choose new targets for the copies."),
    )
}
