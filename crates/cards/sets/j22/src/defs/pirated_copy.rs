use crate::helpers::*;
use crate::ids::PIRATED_COPY;
use mtg_engine_core::ability::{
    Ability, CopyCountersIf, CopyExceptions, DamageRecipient, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Pirated Copy: You may have this creature enter as a copy of any creature on the battlefield, except it's a Pirate in addition to its other types and it has "Whenever this creature or another creature with the same name deals combat damage to a player, you draw a card."
pub fn card() -> CardDefinition {
    let steals = Ability::triggered(
        Trigger::deals_damage(
            ObjectFilter::creature().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature().shares(SharedQuality::Name, ObjectFilter::attached_self()),
            ]),
            Some(true),
            DamageRecipient::Player(Who::Any),
        ),
        vec![],
        Effect::draw(1),
    )
    .with_text("Whenever this creature or another creature with the same name deals combat damage to a player, you draw a card.");
    CardDefinition::creature(
        PIRATED_COPY,
        "Pirated Copy",
        "{4}{U}",
        &["Shapeshifter", "Pirate"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        // Rule 205.3d (and its ruling): it's a Pirate only if what it
        // copies is a creature as printed.
        except: CopyExceptions {
            add_abilities: vec![steals],
            ..Default::default()
        }
        .except_if(
            CopyCountersIf::CopyIs(CardType::Creature),
            CopyExceptions {
                add_subtypes: strings(&["Pirate"]),
                ..Default::default()
            },
        ),
        then: None,
    }))
}
