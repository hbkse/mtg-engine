use crate::ids::INVADER_PARASITE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::{ObjectFilter, SharedQuality, TargetSpec};

// Invader Parasite: Imprint — When this creature enters, exile target land.
// Whenever a land an opponent controls with the same name as the exiled card enters, this creature deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INVADER_PARASITE,
        "Invader Parasite",
        "{3}{R}{R}",
        &["Phyrexian", "Insect"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("Imprint — When this creature enters, exile target land."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .opponent_controls()
                    .shares(
                        SharedQuality::Name,
                        ObjectFilter::card_in_exile().exiled_with_source(),
                    ),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever a land an opponent controls with the same name as the exiled card enters, this creature deals 2 damage to that player."),
    )
}
