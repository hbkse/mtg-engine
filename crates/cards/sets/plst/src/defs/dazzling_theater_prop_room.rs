use crate::ids::DAZZLING_THEATER_PROP_ROOM;
use mtg_engine_core::ability::{Ability, Keyword::Convoke, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Dazzling Theater // Prop Room
// Dazzling Theater: Creature spells you cast have convoke.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Prop Room: Untap each creature you control during each other player's untap step.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = DAZZLING_THEATER_PROP_ROOM;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Dazzling Theater", "{3}{W}")
            .with_subtypes(&["Room"])
            .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
                spells: ObjectFilter::spell().with_type(CardType::Creature),
                ability: Box::new(Ability::Keyword(Convoke)),
            })),
        CardDefinition::enchantment(id, "Prop Room", "{2}{W}")
            .with_subtypes(&["Room"])
            .with_ability(Ability::Static(
                StaticAbility::UntapDuringOtherPlayersUntapSteps {
                    filter: ObjectFilter::creature().you_control(),
                },
            )),
    )
}
