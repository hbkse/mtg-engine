use crate::helpers::*;
use crate::ids::DANCE_OF_MANY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dance of Many: When this enchantment enters, create a token that's a copy of target nontoken creature.
// When this enchantment leaves the battlefield, exile the token.
// When the token leaves the battlefield, sacrifice this enchantment.
// At the beginning of your upkeep, sacrifice this enchantment unless you pay {U}{U}.
// Rule 607.2c: the leaves abilities are linked to the token the enters
// ability created.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DANCE_OF_MANY, "Dance of Many", "{U}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().token(false))],
                Effect::seq(vec![
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::Target(0),
                        count: 1.into(),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: false,
}.named("created"),
                    Effect::Link(Objects::named("created")),
                ]),
            )
            .with_text("When this enchantment enters, create a token that's a copy of target nontoken creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::exile(Objects::LinkedToThis),
            )
            .with_text("When this enchantment leaves the battlefield, exile the token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::permanent().linked_to_source()),
                vec![],
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            )
            .with_text("When the token leaves the battlefield, sacrifice this enchantment."),
        )
        .with_ability(
            // Rule 118.12: "unless you pay".
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{U}{U}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                        ObjectFilter::attached_self(),
                    )))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this enchantment unless you pay {U}{U}."),
        )
}
