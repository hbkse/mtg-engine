use crate::helpers::*;
use crate::ids::WALL_CRAWL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wall Crawl: When this enchantment enters, create a 2/1 green Spider creature token with reach, then you gain 1 life for each Spider you control.
// Spiders you control get +1/+1 and can't be blocked by creatures with defender.
pub fn card() -> CardDefinition {
    let spiders = || ObjectFilter::permanent().subtype("Spider").you_control();
    CardDefinition::enchantment(WALL_CRAWL, "Wall Crawl", "{3}{G}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("spm", token_ids::SPIDER_2_1_GREEN), 1),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(spiders()),
                },
            ]))
            .with_text("When this enchantment enters, create a 2/1 green Spider creature token with reach, then you gain 1 life for each Spider you control."),
        )
        .with_ability(Ability::anthem(spiders(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: spiders(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature().with_keyword(Keyword::Defender),
            ),
        }))
}
