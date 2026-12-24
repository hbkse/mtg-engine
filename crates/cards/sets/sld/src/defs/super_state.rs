use crate::helpers::*;
use crate::ids::SUPER_STATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Super State: Enchant creature you control
// Enchanted creature has base power and toughness 9/9 and has flying, first strike, trample, and haste.
// Whenever enchanted creature deals combat damage to an opponent, it deals that much damage to each other opponent.
//
// With two players there's no other opponent (102.2): the last ability triggers
// and deals no damage.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SUPER_STATE, "Super State", "{7}", creatures_you_control())
        .legendary()
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_base_pt: Some((9, 9)),
                add_abilities: [
                    Keyword::Flying,
                    Keyword::FirstStrike,
                    Keyword::Trample,
                    Keyword::Haste,
                ]
                .map(Ability::Keyword)
                .to_vec(),
                ..Default::default()
            },
        }))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::player_dealt_damage(Who::Opponent, Some(true))
                        .source(ObjectFilter::attached()),
                ),
                vec![],
                Effect::seq(vec![]),
            )
            .with_text("Whenever enchanted creature deals combat damage to an opponent, it deals that much damage to each other opponent."),
        )
}
