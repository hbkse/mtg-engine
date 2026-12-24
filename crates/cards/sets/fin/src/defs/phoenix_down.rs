use crate::helpers::*;
use crate::ids::PHOENIX_DOWN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phoenix Down: {1}{W}, {T}, Exile this artifact: Choose one —
// • Return target creature card with mana value 4 or less from your graveyard to the battlefield tapped.
// • Exile target Skeleton, Spirit, or Zombie.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHOENIX_DOWN, "Phoenix Down", "{W}").with_ability(
        // Rules 700.2 / 700.2a: the mode is chosen as it's activated.
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .max_mana_value(4)
                            .you_own(),
                    )],
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: true,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ),
                SpellMode::new(
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .subtype("Skeleton")
                            .subtype("Spirit")
                            .subtype("Zombie"),
                    )],
                    Effect::exile(Objects::Target(0)),
                ),
            ],
            ..ActivatedAbility::new(
                vec![mana("{1}{W}"), Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .with_text("{1}{W}, {T}, Exile this artifact: Choose one —"),
    )
}
