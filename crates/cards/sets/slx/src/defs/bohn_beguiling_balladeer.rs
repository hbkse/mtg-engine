use crate::helpers::*;
use crate::ids::BOHN_BEGUILING_BALLADEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bohn, Beguiling Balladeer: Each nonland card in your hand without foretell has foretell. Its foretell cost is equal to its mana cost reduced by {2}. (During your turn, you may pay {2} and exile it from your hand face down. Cast it on a later turn for its foretell cost.)
// Whenever you cast your second spell each turn, goad target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOHN_BEGUILING_BALLADEER, "Bohn, Beguiling Balladeer", "{1}{U}{R}", &["Human", "Bard"], 3, 3)
        .legendary()
        // Rules 702.143d-e / 613.1f: a granted foretell; a card foretold this
        // way keeps that cost in exile.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_hand()
                .you_own()
                .not_type(CardType::Land)
                .with_keyword_ability(KeywordAbility::Foretell, false),
            ability: Box::new(Ability::Foretell(KeywordCost::ItsManaCostLess(2))),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::goad(Objects::Target(0)),
            )
            .with_text("Whenever you cast your second spell each turn, goad target creature an opponent controls."),
        )
}
