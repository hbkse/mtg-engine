use crate::helpers::*;
use crate::ids::SKIRK_FIRE_MARSHAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Skirk Fire Marshal: Protection from red
// Tap five untapped Goblins you control: This creature deals 10 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRK_FIRE_MARSHAL,
        "Skirk Fire Marshal",
        "{3}{R}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Goblin").you_control(), 5)],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature()),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(10),
            },
        )
        .with_text("Tap five untapped Goblins you control: This creature deals 10 damage to each creature and each player."),
    )
}
