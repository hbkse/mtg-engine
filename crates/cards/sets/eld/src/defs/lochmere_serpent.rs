use crate::helpers::*;
use crate::ids::LOCHMERE_SERPENT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lochmere Serpent: Flash
// {U}, Sacrifice an Island: This creature can't be blocked this turn.
// {B}, Sacrifice a Swamp: You gain 1 life and draw a card.
// {U}{B}: Exile five target cards from an opponent's graveyard. Return this card from your graveyard to your hand. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOCHMERE_SERPENT,
        "Lochmere Serpent",
        "{4}{U}{B}",
        &["Serpent"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::activated(
            vec![
                mana("{U}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Island").you_control()),
            ],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{U}, Sacrifice an Island: This creature can't be blocked this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Swamp").you_control()),
            ],
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text("{B}, Sacrifice a Swamp: You gain 1 life and draw a card."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            from_graveyard: true,
            ..ActivatedAbility::new(
                vec![mana("{U}{B}")],
                vec![
                    TargetSpec::object(ObjectFilter::card_in_graveyard().opponent_controls())
                        .exactly(Amount::Fixed(5)),
                ],
                Effect::seq(vec![
                    Effect::exile(Objects::EachTarget),
                    Effect::ReturnToHand(Objects::This),
                ]),
            )
        })
        .with_text("{U}{B}: Exile five target cards from an opponent's graveyard. Return this card from your graveyard to your hand. Activate only as a sorcery."),
    )
}
