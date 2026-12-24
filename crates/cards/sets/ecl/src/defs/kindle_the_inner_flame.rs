use crate::ids::KINDLE_THE_INNER_FLAME;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Kindle the Inner Flame: Create a token that's a copy of target creature you control, except it has haste and "At the beginning of the end step, sacrifice this token."
// Flashback—{1}{R}, Behold three Elementals. (You may cast this card from your graveyard for its flashback cost. Then exile it. To behold an Elemental, choose an Elemental you control or reveal an Elemental card from your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KINDLE_THE_INNER_FLAME, "Kindle the Inner Flame", "{3}{R}")
        .also_type(Kindred)
        .with_subtypes(&["Elemental"])
        .spell(
            vec![TargetSpec::creature().you_control()],
            // Rule 707.9b: the exceptions are part of the copy.
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![
                    Ability::Keyword(Haste),
                    Ability::triggered(
                        Trigger::step_begins(Step::End, Who::Any),
                        vec![],
                        Effect::sacrifice(Objects::This),
                    )
                    .with_text("At the beginning of the end step, sacrifice this token."),
                ],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
            },
        )
        .with_ability(Ability::flashback("{1}{R}"))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Elemental"),
            count: 3,
            exile: false,
        }))
}
