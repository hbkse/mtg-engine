use crate::helpers::*;
use crate::ids::KASSANDRA_EAGLE_BEARER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kassandra, Eagle Bearer: Haste
// When Kassandra enters, search your graveyard, hand, and library for a card named The Spear of Leonidas, put it onto the battlefield, then shuffle.
// Whenever a creature you control with a legendary Equipment attached to it deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KASSANDRA_EAGLE_BEARER, "Kassandra, Eagle Bearer", "{1}{R}{W}", &["Human", "Assassin", "Warrior"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![
                    CardSource::GraveyardOf(PlayerRef::Controller),
                    CardSource::HandOf(PlayerRef::Controller),
                    CardSource::LibraryOf(PlayerRef::Controller),
                ]),
                filter: ObjectFilter::in_zone(FilterZone::Any).named("The Spear of Leonidas"),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            })
            .with_text("When Kassandra enters, search your graveyard, hand, and library for a card named The Spear of Leonidas, put it onto the battlefield, then shuffle."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control().has_attached(
                        ObjectFilter::permanent()
                            .subtype("Equipment")
                            .supertype(Supertype::Legendary),
                    ),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a creature you control with a legendary Equipment attached to it deals combat damage to a player, draw a card."),
        )
}
