use crate::ids::WREXIAL_THE_RISEN_DEEP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wrexial, the Risen Deep: Islandwalk, swampwalk (This creature can't be blocked as long as defending player controls an Island or a Swamp.)
// Whenever Wrexial deals combat damage to a player, you may cast target instant or sorcery card from that player's graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WREXIAL_THE_RISEN_DEEP, "Wrexial, the Risen Deep", "{3}{U}{U}{B}", &["Kraken"], 5, 8)
        .legendary()
        .with_keywords(&[Keyword::Islandwalk, Keyword::Swampwalk])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        .owned_by(ControllerFilter::Opponent),
                )],
                Effect::cast_any_number(Objects::Target(0), true).exiled_instead_of_graveyard(),
            )
            .with_text("Whenever Wrexial deals combat damage to a player, you may cast target instant or sorcery card from that player's graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead."),
        )
}
