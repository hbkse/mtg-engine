use crate::helpers::*;
use crate::ids::IMMOLATION_SHAMAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Immolation Shaman: Whenever an opponent activates an ability of an artifact, creature, or land that isn't a mana ability, this creature deals 1 damage to that player.
// {3}{R}{R}: This creature gets +3/+3 and gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMMOLATION_SHAMAN,
        "Immolation Shaman",
        "{1}{R}",
        &["Lizard", "Shaman"],
        1,
        3,
    )
    .with_ability(
        // Rule 602.2a; mana abilities record no activation event.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::Opponent)
                    .source(ObjectFilter::permanent().any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Land,
                    ])),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever an opponent activates an ability of an artifact, creature, or land that isn't a mana ability, this creature deals 1 damage to that player."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(3, 3),
                Effect::gain_keyword(Objects::This, Keyword::Menace),
            ]),
        )
        .with_text("{3}{R}{R}: This creature gets +3/+3 and gains menace until end of turn."),
    )
}
