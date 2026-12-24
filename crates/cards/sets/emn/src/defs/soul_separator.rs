use crate::helpers::*;
use crate::ids::SOUL_SEPARATOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Soul Separator: {5}, {T}, Sacrifice this artifact: Exile target creature card from your graveyard. Create a token that's a copy of that card, except it's 1/1, it's a Spirit in addition to its other types, and it has flying. Create a black Zombie creature token with power equal to that card's power and toughness equal to that card's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SOUL_SEPARATOR, "Soul Separator", "{3}").with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                token_copy(
                    Objects::Target(0),
                    CopyExceptions {
                        power_toughness: Some((1, 1)),
                        add_subtypes: vec!["Spirit".to_string()],
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        ..Default::default()
                    },
                ),
                Effect::sized_tokens_pt(
                    token("jou", token_ids::ZOMBIE_X_X_BLACK),
                    Amount::Fixed(1),
                    Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                    Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    },
                ),
            ]),
        )
        .with_text("{5}, {T}, Sacrifice this artifact: Exile target creature card from your graveyard. Create a token that's a copy of that card, except it's 1/1, it's a Spirit in addition to its other types, and it has flying. Create a black Zombie creature token with power equal to that card's power and toughness equal to that card's toughness."),
    )
}
