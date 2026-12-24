use crate::helpers::*;
use crate::ids::OX_DROVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ox Drover: Vigilance
// This creature can't be blocked by Oxen.
// Whenever this creature enters or attacks, target opponent creates a 2/4 white Ox creature token and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OX_DROVER, "Ox Drover", "{3}{W}", &["Human", "Peasant"], 4, 4)
        .with_keywords(&[Vigilance])
        // Rule 509.1b.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Ox")),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::create_tokens_for(
                        PlayerRef::Target(0),
                        token("woc", token_ids::OX_2_4_WHITE),
                        Amount::Fixed(1),
                    ),
                    Effect::draw(1),
                ]),
            )
            .with_text("Whenever this creature enters or attacks, target opponent creates a 2/4 white Ox creature token and you draw a card."),
        )
}
