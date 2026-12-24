use crate::helpers::*;
use crate::ids::PRE_WAR_FORMALWEAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pre-War Formalwear: When this Equipment enters, return target creature card with mana value 3 or less from your graveyard to the battlefield and attach this Equipment to it.
// Equipped creature gets +2/+2 and has vigilance.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PRE_WAR_FORMALWEAR, "Pre-War Formalwear", "{2}{W}", "{3}")
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )], Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }
                .named("returned"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("returned"),
                },
            ]))
            .with_text("When this Equipment enters, return target creature card with mana value 3 or less from your graveyard to the battlefield and attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
}
