use crate::ids::EFREET_FLAMEPAINTER;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Efreet Flamepainter: Double strike
// Whenever this creature deals combat damage to a player, you may cast target instant or sorcery card from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EFREET_FLAMEPAINTER,
        "Efreet Flamepainter",
        "{3}{R}",
        &["Efreet", "Shaman"],
        1,
        4,
    )
    .with_keywords(&[DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
            )],
            Effect::CastIfAble {
less: 0,
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                free: true,
                optional: true,
                exiled_instead_of_graveyard: true,
                cost: None,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may cast target instant or sorcery card from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead."),
    )
}
