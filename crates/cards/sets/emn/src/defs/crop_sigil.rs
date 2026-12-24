use crate::helpers::*;
use crate::ids::CROP_SIGIL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crop Sigil: At the beginning of your upkeep, you may mill a card.
// Delirium — {2}{G}, Sacrifice this enchantment: Return up to one target creature card and up to one target land card from your graveyard to your hand. Activate only if there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    let yours = |t: CardType| {
        TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().with_type(t)).optional()
    };
    CardDefinition::enchantment(CROP_SIGIL, "Crop Sigil", "{G}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    }),
                },
            )
            .with_text("At the beginning of your upkeep, you may mill a card."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(delirium()),
                ..ActivatedAbility::new(
                    vec![mana("{2}{G}"), Cost::SacrificeThis],
                    vec![yours(CardType::Creature), yours(CardType::Land).separate_word()],
                    Effect::ReturnToHand(Objects::EachTarget),
                )
            })
            .with_text("Delirium — {2}{G}, Sacrifice this enchantment: Return up to one target creature card and up to one target land card from your graveyard to your hand. Activate only if there are four or more card types among cards in your graveyard."),
        )
}
