use crate::helpers::*;
use crate::ids::BARBFLARE_GREMLIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, ManaProduce, Objects, PlayerRef,
};
use mtg_engine_core::target::ObjectFilter;

// Barbflare Gremlin: First strike, haste
// Whenever a player taps a land for mana, if this creature is tapped, that player adds one mana of any type that land produced. Then that land deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARBFLARE_GREMLIN,
        "Barbflare Gremlin",
        "{3}{R}",
        &["Gremlin"],
        3,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().tapped(true),
            },
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::Triggering,
                    effect: Box::new(Effect::produce(ManaProduce::OneOfTypesProduced)),
                },
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("Whenever a player taps a land for mana, if this creature is tapped, that player adds one mana of any type that land produced. Then that land deals 1 damage to that player."),
    )
}
