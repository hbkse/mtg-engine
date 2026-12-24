use crate::ids::CHANDRA_FLAMES_CATALYST;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra, Flame's Catalyst: +1: Chandra deals 3 damage to each opponent.
// −2: You may cast target red instant or sorcery card from your graveyard. If that spell would be put into your graveyard, exile it instead.
// −8: Discard your hand, then draw seven cards. Until end of turn, you may cast spells from your hand without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_FLAMES_CATALYST,
        "Chandra, Flame's Catalyst",
        "{4}{R}{R}",
        "Chandra",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("+1: Chandra deals 3 damage to each opponent."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .color(Color::Red)
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
            )],
            // Rules 608.2g / 614.1a.
            Effect::CastIfAble {
less: 0,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                free: false,
                optional: true,
                exiled_instead_of_graveyard: true,
                cost: None,
            },
        )
        .with_text("−2: You may cast target red instant or sorcery card from your graveyard. If that spell would be put into your graveyard, exile it instead."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::draw(7),
                // Rules 118.9 / 601.3: an alternative cost for spells cast
                // from your hand, until end of turn.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::cast_without_paying_mana_cost(ObjectFilter::spell().cast_from_hand(), Who::You))]),
            ]),
        )
        .with_text("−8: Discard your hand, then draw seven cards. Until end of turn, you may cast spells from your hand without paying their mana costs."),
    )
}
