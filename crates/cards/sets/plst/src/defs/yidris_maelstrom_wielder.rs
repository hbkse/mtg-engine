use crate::ids::YIDRIS_MAELSTROM_WIELDER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Yidris, Maelstrom Wielder: Trample
// Whenever Yidris deals combat damage to a player, as you cast spells from your hand this turn, they gain cascade. (When you cast the spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YIDRIS_MAELSTROM_WIELDER,
        "Yidris, Maelstrom Wielder",
        "{U}{B}{R}{G}",
        &["Ogre", "Wizard"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            // Rule 702.85c: once for each time this resolved, each triggering.
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::SpellsYouCastHave {
                    spells: ObjectFilter::spell().cast_from_hand(),
                    ability: Box::new(Ability::cascade()),
                },
            ),
        )
        .with_text(
            "Whenever Yidris deals combat damage to a player, as you cast spells from your hand this turn, they gain cascade. (When you cast the spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)",
        ),
    )
}
