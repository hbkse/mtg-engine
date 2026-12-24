use crate::ids::TEFERI_TIME_RAVELER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Teferi, Time Raveler: Each opponent can cast spells only any time they could cast a sorcery.
// +1: Until your next turn, you may cast sorcery spells as though they had flash.
// −3: Return up to one target artifact, creature, or enchantment to its owner's hand. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEFERI_TIME_RAVELER,
        "Teferi, Time Raveler",
        "{1}{W}{U}",
        "Teferi",
        4,
    )
    .legendary()
    // Rules 307.1 / 101.2 / 613.10.
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::Opponent,
        ability: Box::new(StaticAbility::CastOnlyAsSorcery),
    }))
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::CastAsThoughFlash {
                    spells: ObjectFilter::spell().with_type(CardType::Sorcery),
                }),
            ]))),
        )
        .with_text("+1: Until your next turn, you may cast sorcery spells as though they had flash."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
            ]))
            .optional()],
            Effect::seq(vec![Effect::ReturnToHand(Objects::Target(0)), Effect::draw(1)]),
        )
        .with_text("−3: Return up to one target artifact, creature, or enchantment to its owner's hand. Draw a card."),
    )
}
