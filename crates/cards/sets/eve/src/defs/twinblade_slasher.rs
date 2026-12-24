use crate::helpers::*;
use crate::ids::TWINBLADE_SLASHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Twinblade Slasher: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// {1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWINBLADE_SLASHER,
        "Twinblade Slasher",
        "{G}",
        &["Elf", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Wither])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::new(
                vec![mana("{1}{G}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
            )
        })
        .with_text(
            "{1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.",
        ),
    )
}
