use crate::helpers::token;
use crate::ids::THIEVES_TOOLS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thieves' Tools: When this Equipment enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Equipped creature can't be blocked as long as its power is 3 or less.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(THIEVES_TOOLS, "Thieves' Tools", "{1}{B}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("afr", token_ids::TREASURE), 1))
                .with_text("When this Equipment enters, create a Treasure token."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached().max_power(3),
            restriction: Restriction::CantBeBlocked,
        }))
}
