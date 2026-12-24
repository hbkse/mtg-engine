use crate::helpers::*;
use crate::ids::AJANI_OUTLAND_CHAPERONE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ajani, Outland Chaperone: +1: Create a 1/1 green and white Kithkin creature token.
// −2: Ajani deals 4 damage to target tapped creature.
// −8: Look at the top X cards of your library, where X is your life total. You may put any number of nonland permanent cards with mana value 3 or less from among them onto the battlefield. Then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        AJANI_OUTLAND_CHAPERONE,
        "Ajani, Outland Chaperone",
        "{1}{W}{W}",
        "Ajani",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("ecl", token_ids::KITHKIN), 1),
        )
        .with_text("+1: Create a 1/1 green and white Kithkin creature token."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::damage(4, 0),
        )
        .with_text("−2: Ajani deals 4 damage to target tapped creature."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::LifeOf(PlayerRef::Controller)),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[Artifact, Creature, Enchantment, Planeswalker, Battle])
                    .max_mana_value(3),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        )
        .with_text("−8: Look at the top X cards of your library, where X is your life total. You may put any number of nonland permanent cards with mana value 3 or less from among them onto the battlefield. Then shuffle."),
    )
}
