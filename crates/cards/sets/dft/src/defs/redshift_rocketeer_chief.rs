use crate::helpers::*;
use crate::ids::REDSHIFT_ROCKETEER_CHIEF;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, ManaProduce, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Redshift, Rocketeer Chief: Vigilance
// {T}: Add X mana of any one color, where X is Redshift's power. Spend this mana only to activate abilities.
// Exhaust — {10}{R}{G}: Put any number of permanent cards from your hand onto the battlefield. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REDSHIFT_ROCKETEER_CHIEF,
        "Redshift, Rocketeer Chief",
        "{R}{G}",
        &["Goblin", "Pilot"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
        restriction: Some(ManaRestriction {
            equip_abilities: false,
            spells: None,
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
            other_costs: false,
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{10}{R}{G}"))],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: permanent_card(FilterZone::Hand),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
            false,
        )
        .with_text("Exhaust — {10}{R}{G}: Put any number of permanent cards from your hand onto the battlefield."),
    )
}
