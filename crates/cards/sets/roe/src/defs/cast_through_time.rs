use crate::helpers::*;
use crate::ids::CAST_THROUGH_TIME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Cast Through Time: Instant and sorcery spells you control have rebound. (Exile the spell as it resolves if you cast it from your hand. At the beginning of your next upkeep, you may cast that card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CAST_THROUGH_TIME, "Cast Through Time", "{4}{U}{U}{U}")
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: instant_or_sorcery_spell(),
            ability: Box::new(Ability::Keyword(Keyword::Rebound)),
        }))
}
