use crate::ids::ORDER_OF_WHITECLAY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Order of Whiteclay: {1}{W}{W}, {Q}: Return target creature card with mana value 3 or less from your graveyard to the battlefield. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORDER_OF_WHITECLAY,
        "Order of Whiteclay",
        "{1}{W}{W}",
        &["Kithkin", "Cleric"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{1}{W}{W}").unwrap()),
                Cost::Untap,
            ],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .max_mana_value(3)
                    .you_control(),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("{1}{W}{W}, {Q}: Return target creature card with mana value 3 or less from your graveyard to the battlefield."),
    )
}
