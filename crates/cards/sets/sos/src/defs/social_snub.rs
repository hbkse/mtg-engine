use crate::helpers::*;
use crate::ids::SOCIAL_SNUB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Social Snub: When you cast this spell while you control a creature, you may copy this spell.
// Each player sacrifices a creature of their choice. Each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOCIAL_SNUB, "Social Snub", "{1}{W}{B}")
        .with_ability(
            Ability::triggered(
                // Rule 603.2: "while" is part of the trigger event, not
                // rechecked as the ability resolves.
                Trigger::While {
                    trigger: Box::new(Trigger::you_cast_this_spell()),
                    condition: Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(creatures_you_control()),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    },
                },
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::copy_spell_same_targets(Objects::Triggering)),
                },
            )
            .with_text(
                "When you cast this spell while you control a creature, you may copy this spell.",
            ),
        )
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                drain(1),
            ]),
        )
}
