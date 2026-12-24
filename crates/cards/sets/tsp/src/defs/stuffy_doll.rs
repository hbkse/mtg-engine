use crate::ids::STUFFY_DOLL;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Stuffy Doll: Indestructible
// As this creature enters, choose a player.
// Whenever this creature is dealt damage, it deals that much damage to the chosen player.
// {T}: This creature deals 1 damage to itself.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STUFFY_DOLL, "Stuffy Doll", "{5}", &["Construct"], 0, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Player))
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ChosenPlayer),
                    amount: Amount::EventAmount,
                },
            )
            .with_text(
                "Whenever this creature is dealt damage, it deals that much damage to the chosen player.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::attached_self()),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("{T}: This creature deals 1 damage to itself."),
        )
}
