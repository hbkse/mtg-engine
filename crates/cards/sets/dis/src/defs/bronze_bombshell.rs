use crate::ids::BRONZE_BOMBSHELL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bronze Bombshell: When a player other than this creature's owner controls it, that player sacrifices it. If the player does, this creature deals 7 damage to the player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRONZE_BOMBSHELL,
        "Bronze Bombshell",
        "{4}",
        &["Construct"],
        4,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            // Rule 603.8: a state trigger. Judged for its controller: they
            // control it and aren't its owner.
            Trigger::State(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent()
                    .you_control()
                    .except(ObjectFilter::permanent().you_own()),
            }),
            vec![],
            Effect::seq(vec![
                Effect::sacrifice(Objects::This).named("sacrificed"),
                Effect::when(
                    Condition::YouSacrificedThisWay,
                    Effect::DealDamage {
                        from: Objects::named("sacrificed"),
                        to: DamageTo::Players(PlayerRef::Controller),
                        amount: 7.into(),
                    },
                ),
            ]),
        )
        .with_text("When a player other than this creature's owner controls it, that player sacrifices it. If the player does, this creature deals 7 damage to the player."),
    )
}
