use crate::helpers::*;
use crate::ids::{THE_MIGHTSTONE_AND_WEAKSTONE, URZA_LORD_PROTECTOR, URZA_PLANESWALKER};
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Urza, Planeswalker (the combined back face of Urza, Lord Protector and
// The Mightstone and Weakstone, rule 713.1):
// You may activate the loyalty abilities of Urza twice each turn rather than only once.
// +2: Artifact, instant, and sorcery spells you cast this turn cost {2} less to cast. You gain 2 life.
// +1: Draw two cards, then discard a card.
// 0: Create two 1/1 colorless Soldier artifact creature tokens.
// −3: Exile target nonland permanent.
// −10: Artifacts and planeswalkers you control gain indestructible until end of turn. Destroy all nonland permanents.
pub fn card() -> CardDefinition {
    let spells = || {
        ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Instant, CardType::Sorcery])
    };
    CardDefinition::planeswalker(URZA_PLANESWALKER, "Urza, Planeswalker", "", "Urza", 7)
        .legendary()
        .meld_back_face([URZA_LORD_PROTECTOR, THE_MIGHTSTONE_AND_WEAKSTONE])
        .with_color_indicator(&[Color::White, Color::Blue])
        // Rule 606.3.
        .with_ability(Ability::Static(StaticAbility::LoyaltyActivationsEachTurn {
            filter: ObjectFilter::attached_self(),
            times: 2,
        }))
        .with_ability(
            Ability::loyalty(
                2,
                vec![],
                Effect::seq(vec![
                    // Rules 118.7a / 611.2c: spells cast later this turn.
                    Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CostReduction {
                            spells: spells(),
                            amount: 2,
                            per: None,
                        })]),
                    Effect::gain_life(2),
                ]),
            )
            .with_text("+2: Artifact, instant, and sorcery spells you cast this turn cost {2} less to cast. You gain 2 life."),
        )
        .with_ability(
            Ability::loyalty(1, vec![], Effect::seq(vec![Effect::draw(2), discard(1)]))
                .with_text("+1: Draw two cards, then discard a card."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::create_tokens(token("bro", token_ids::SOLDIER_1_1_COLORLESS), 2),
            )
            .with_text("0: Create two 1/1 colorless Soldier artifact creature tokens."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![TargetSpec::object(nonland_permanent())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("−3: Exile target nonland permanent."),
        )
        .with_ability(
            Ability::loyalty(
                -10,
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(
                        Objects::Matching(
                            ObjectFilter::permanent()
                                .any_type(&[CardType::Artifact, CardType::Planeswalker])
                                .you_control(),
                        ),
                        Keyword::Indestructible,
                    ),
                    Effect::Destroy(Objects::Matching(nonland_permanent())),
                ]),
            )
            .with_text("−10: Artifacts and planeswalkers you control gain indestructible until end of turn. Destroy all nonland permanents."),
        )
}
