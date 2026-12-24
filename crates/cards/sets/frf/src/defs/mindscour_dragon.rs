use crate::ids::MINDSCOUR_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mindscour Dragon: Flying
// Whenever this creature deals combat damage to an opponent, target player mills four cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINDSCOUR_DRAGON, "Mindscour Dragon", "{4}{U}{U}", &["Dragon"], 4, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Player(Who::Opponent)),
            vec![TargetSpec::player()],
            Effect::Mill { player: PlayerRef::Target(0), count: Amount::Fixed(4) },
        )
        .with_text("Whenever this creature deals combat damage to an opponent, target player mills four cards."),
    )
}
