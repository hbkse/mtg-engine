use crate::helpers::*;
use crate::ids::IMMORTUS_MASTER_OF_ETERNITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Immortus, Master of Eternity: {T}: Add {U} for each card you've drawn this turn. Spend this mana only to cast noncreature spells.
// Power-up — {5}{U}{U}: Each player shuffles their hand and graveyard into their library, then draws seven cards. Put a +1/+1 counter on Immortus. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(IMMORTUS_MASTER_OF_ETERNITY, "Immortus, Master of Eternity", "{2}{U}{U}", &["Human", "Hero", "Villain"], 2, 2)
.legendary()
.with_ability(tap_mana_ability(Effect::ProduceMana {
    mana: ManaProduce::ChoiceCounted { options: vec![ManaType::Blue], count: Amount::cards_drawn_this_turn() },
    restriction: Some(ManaRestriction { spells: Some(noncreature_spell()), ..Default::default() }),
    rider: None,
    persistent: false,
}))
.with_ability(Ability::power_up(
    vec![mana("{5}{U}{U}")],
    vec![],
    Effect::seq(vec![
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                ])),
                position: LibraryPosition::Shuffled,
            }),
        },
        Effect::DrawCards { player: PlayerRef::EachPlayer, count: Amount::Fixed(7) },
        Effect::plus_one_counters_on_self(1),
    ]),
).with_text("Power-up — {5}{U}{U}: Each player shuffles their hand and graveyard into their library, then draws seven cards. Put a +1/+1 counter on Immortus."))
}
