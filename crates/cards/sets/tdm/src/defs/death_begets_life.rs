use crate::ids::DEATH_BEGETS_LIFE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Enchantment;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Death Begets Life: Destroy all creatures and enchantments. Draw a card for each permanent destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATH_BEGETS_LIFE, "Death Begets Life", "{5}{B}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().with_type(Enchantment),
            ))
            .named("destroyed"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("destroyed"),
            },
        ]),
    )
}
