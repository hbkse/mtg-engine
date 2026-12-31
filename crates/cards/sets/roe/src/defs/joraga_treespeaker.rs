use crate::helpers::*;
use crate::ids::JORAGA_TREESPEAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::ObjectFilter;

// Joraga Treespeaker: Level up {1}{G} ({1}{G}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-4
// 1/2
// {T}: Add {G}{G}.
// LEVEL 5+
// 1/4
// Elves you control have "{T}: Add {G}{G}."
pub fn card() -> CardDefinition {
    let gg = || {
        tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green]),
            restriction: None,
            rider: None,
            persistent: false,
        })
    };
    CardDefinition::creature(
        JORAGA_TREESPEAKER,
        "Joraga Treespeaker",
        "{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::level_up("{1}{G}"))
    .level_band(1, Some(4), 1, 2, vec![gg()])
    .level_band(
        5,
        None,
        1,
        4,
        vec![Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().you_control().subtype("Elf"),
            ability: Box::new(gg()),
        })],
    )
}
