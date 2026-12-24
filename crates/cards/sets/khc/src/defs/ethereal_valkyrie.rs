use crate::helpers::*;
use crate::ids::ETHEREAL_VALKYRIE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ethereal Valkyrie: Flying
// Whenever this creature enters or attacks, draw a card, then exile a card from your hand face down. It becomes foretold. Its foretell cost is its mana cost reduced by {2}. (On a later turn, you may cast it for its foretell cost, even if this creature has left the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHEREAL_VALKYRIE,
        "Ethereal Valkyrie",
        "{4}{W}{U}",
        &["Spirit", "Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_hand().you_control(),
                    1,
                )
                .named("chosen"),
                Effect::ExileFaceDown(Objects::named("chosen")).named("exiled"),
                Effect::BecomeForetold(Objects::named("exiled")),
                Effect::GiveForetellCost {
                    what: Objects::named("exiled"),
                    cost: KeywordCost::ItsManaCostLess(2),
                },
            ]),
        )
        .with_text("Whenever this creature enters or attacks, draw a card, then exile a card from your hand face down. It becomes foretold. Its foretell cost is its mana cost reduced by {2}. (On a later turn, you may cast it for its foretell cost, even if this creature has left the battlefield.)"),
    )
}
