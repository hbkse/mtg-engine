use crate::helpers::*;
use crate::ids::AMBUSH_COMMANDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Ambush Commander: Forests you control are 1/1 green Elf creatures that are still lands.
// {1}{G}, Sacrifice an Elf: Target creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBUSH_COMMANDER,
        "Ambush Commander",
        "{3}{G}{G}",
        &["Elf"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: of_type("Forest").with_type(CardType::Land).you_control(),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Creature],
            add_subtypes: strings(&["Elf"]),
            set_colors: Some(vec![Color::Green]),
            set_base_pt: Some((1, 1)),
            ..Default::default()
        },
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), sacrifice_a("Elf")],
            vec![TargetSpec::creature()],
            Effect::pump(0, 3, 3),
        )
        .with_text("{1}{G}, Sacrifice an Elf: Target creature gets +3/+3 until end of turn."),
    )
}
