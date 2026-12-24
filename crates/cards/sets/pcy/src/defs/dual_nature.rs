use crate::helpers::*;
use crate::ids::DUAL_NATURE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Dual Nature: Whenever a nontoken creature enters, its controller creates a token that's a copy of that creature.
// Whenever a nontoken creature leaves the battlefield, exile all tokens with the same name as that creature.
// When this enchantment leaves the battlefield, exile all tokens created with this enchantment.
pub fn card() -> CardDefinition {
    let nontoken_creature = || ObjectFilter::creature().token(false);
    CardDefinition::enchantment(DUAL_NATURE, "Dual Nature", "{4}{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(nontoken_creature()),
                vec![],
                Effect::seq(vec![
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::Triggering,
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: Some(PlayerRef::ControllerOf(That::Triggering)),
                        except: Default::default(),
                        tapped: false,
}.named("created"),
                    // Rule 607.2c: created with this enchantment.
                    Effect::Link(Objects::named("created")),
                ]),
            )
            .with_text("Whenever a nontoken creature enters, its controller creates a token that's a copy of that creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(nontoken_creature()),
                vec![],
                // Its name as it last existed on the battlefield (608.2h).
                Effect::exile(Objects::Matching(
                    ObjectFilter::permanent().token(true).same_name_as(Objects::Triggering),
                )),
            )
            .with_text("Whenever a nontoken creature leaves the battlefield, exile all tokens with the same name as that creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::exile(Objects::LinkedToThis),
            )
            .with_text("When this enchantment leaves the battlefield, exile all tokens created with this enchantment."),
        )
}
