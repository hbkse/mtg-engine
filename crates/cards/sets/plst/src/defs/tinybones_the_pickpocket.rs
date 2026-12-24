use crate::ids::TINYBONES_THE_PICKPOCKET;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tinybones, the Pickpocket: Deathtouch
// Whenever Tinybones deals combat damage to a player, you may cast target nonland permanent card from that player's graveyard, and mana of any type can be spent to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TINYBONES_THE_PICKPOCKET,
        "Tinybones, the Pickpocket",
        "{B}",
        &["Skeleton", "Rogue"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Planeswalker,
                        CardType::Battle,
                    ])
                    .triggering_player_controls(),
            )],
            Effect::CastIfAble {
less: 0,
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                free: false,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
                any_mana: true,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
            },
        )
        .with_text("Whenever Tinybones deals combat damage to a player, you may cast target nonland permanent card from that player's graveyard, and mana of any type can be spent to cast that spell."),
    )
}
