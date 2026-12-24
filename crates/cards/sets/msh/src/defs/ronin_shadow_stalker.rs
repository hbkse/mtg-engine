use crate::helpers::*;
use crate::ids::RONIN_SHADOW_STALKER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ronin, Shadow Stalker: Pay 2 life: Add two mana of any one color. Spend this mana only to cast Equipment spells or activate equip abilities. Activate only once each turn.
// {T}, Sacrifice an Equipment attached to Ronin: Target creature gets -4/-4 until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RONIN_SHADOW_STALKER,
        "Ronin, Shadow Stalker",
        "{2}{B}",
        &["Human", "Rogue", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        once_per_turn: true,
        ..ActivatedAbility::new(
            vec![Cost::PayLife(2)],
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: all_colors(),
                    count: 2,
                },
                // Rules 106.6 / 702.6a.
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().subtype("Equipment")),
                    abilities_of: None,
                    other_costs: false,
                    equip_abilities: true,
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )
    }))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .subtype("Equipment")
                            .attached_to_this(),
                    ),
                ],
                vec![TargetSpec::creature()],
                Effect::pump(0, -4, -4),
            )
        })
        .with_text("{T}, Sacrifice an Equipment attached to Ronin: Target creature gets -4/-4 until end of turn. Activate only as a sorcery."),
    )
}
