use crate::helpers::*;
use crate::ids::XEKETH_REVENIST_FAITHFUL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Xeketh, Revenist Faithful: Each sea monster spell you cast has emerge. The emerge cost is equal to its mana cost. (You may cast a Kraken, Leviathan, Octopus, Serpent, or Whale spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// Whenever a creature you control enters, if it emerged, draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    let sea_monster = ["Kraken", "Leviathan", "Octopus", "Serpent", "Whale"]
        .map(|t| ObjectFilter::spell().subtype(t));
    CardDefinition::creature(
        XEKETH_REVENIST_FAITHFUL,
        "Xeketh, Revenist Faithful",
        "{1}{B}{G}{U}",
        &["Squid", "Warlock"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().any_of(sea_monster.to_vec()),
        ability: Box::new(Ability::emerge_its_mana_cost()),
    }))
    .with_ability(
        // Rule 702.119a: "emerged": its emerge cost was paid.
        Ability::triggered_if(
            Trigger::enters(ObjectFilter::creature().you_control()),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::permanent()
                    .with(Predicate::AlternativeCostPaid(AlternativeCost::Emerge)),
            },
            vec![],
            Effect::seq(vec![Effect::draw(2), discard(1)]),
        )
        .with_text("Whenever a creature you control enters, if it emerged, draw two cards, then discard a card."),
    )
}
