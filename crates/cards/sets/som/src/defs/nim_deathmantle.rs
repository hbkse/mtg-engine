use crate::helpers::*;
use crate::ids::NIM_DEATHMANTLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Nim Deathmantle: Equipped creature gets +2/+2, has intimidate, and is a black Zombie. (A creature with intimidate can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Whenever a nontoken creature is put into your graveyard from the battlefield, you may pay {4}. If you do, return that card to the battlefield and attach this Equipment to it.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(NIM_DEATHMANTLE, "Nim Deathmantle", "{2}", "{4}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Intimidate))
        // Rule 205.1a / 105.3: its color and creature types are replaced.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_colors: Some(vec![Color::Black]),
                set_subtypes: Some(vec!["Zombie".to_string()]),
                ..Default::default()
            },
        }))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::creature().token(false).owned_by(ControllerFilter::You),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{4}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::Triggering,
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }.named("entered"),
                        Effect::Attach {
                            what: Objects::This,
                            to: Objects::named("entered"),
                        },
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a nontoken creature is put into your graveyard from the battlefield, you may pay {4}. If you do, return that card to the battlefield and attach this Equipment to it."),
        )
}
