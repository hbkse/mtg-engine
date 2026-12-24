use crate::ids::THE_FORETOLD_SOLDIER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Foretold Soldier: This creature must be blocked if able.
// This creature can't be blocked by more than one creature.
// Whenever this creature deals damage, exile it face down. It becomes foretold.
// Foretell {1}{G} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_FORETOLD_SOLDIER,
        "The Foretold Soldier",
        "{2}{G}{G}",
        &["Alien", "Zombie", "Soldier"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::must_be_blocked_if_able(),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Anything,
            ),
            vec![],
            Effect::seq(vec![
                // Rule 400.7: only from the battlefield.
                Effect::ExileFaceDown(Objects::Matching(ObjectFilter::attached_self()))
                    .named("exiled"),
                Effect::BecomeForetold(Objects::named("exiled")),
            ]),
        )
        .with_text("Whenever this creature deals damage, exile it face down. It becomes foretold."),
    )
    .with_ability(Ability::foretell("{1}{G}"))
}
