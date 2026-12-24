use crate::helpers::*;
use crate::ids::WOLFRIDERS_SADDLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wolfrider's Saddle: When this Equipment enters, create a 2/2 green Wolf creature token, then attach this Equipment to it.
// Equipped creature gets +1/+1 and can't be blocked by more than one creature.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WOLFRIDERS_SADDLE, "Wolfrider's Saddle", "{3}{G}", "{3}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("m20", token_ids::WOLF_2_2_GREEN), 1).named("created"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("created"),
                },
            ]))
            .with_text("When this Equipment enters, create a 2/2 green Wolf creature token, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::MaxBlockers(1),
        }))
}
