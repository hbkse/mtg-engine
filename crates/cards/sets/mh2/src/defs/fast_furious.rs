use crate::helpers::*;
use crate::ids::FAST_FURIOUS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fast // Furious
// Fast ({2}{R}, Instant): Discard a card, then draw two cards.
// Furious ({3}{R}{R}, Sorcery): Furious deals 3 damage to each creature without flying.
pub fn card() -> CardDefinition {
    let id = FAST_FURIOUS;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Fast", "{2}{R}")
            .spell(vec![], Effect::seq(vec![discard(1), Effect::draw(2)])),
        CardDefinition::sorcery(id, "Furious", "{3}{R}{R}").spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                amount: Amount::Fixed(3),
            },
        ),
    )
}
