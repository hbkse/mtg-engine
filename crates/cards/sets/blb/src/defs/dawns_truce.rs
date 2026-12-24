use crate::ids::DAWNS_TRUCE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::ObjectFilter;

// Dawn's Truce: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a card before its other effects.)
// You and permanents you control gain hexproof until end of turn. If the gift was promised, permanents you control also gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    let permanents = || Objects::Matching(ObjectFilter::permanent().you_control());
    CardDefinition::instant(DAWNS_TRUCE, "Dawn's Truce", "{1}{W}")
        .gift(Gift::Card)
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::you_have(
                    Ability::Keyword(Keyword::Hexproof),
                ))]),
                Effect::gain_keyword(permanents(), Keyword::Hexproof),
                Effect::when(
                    Condition::GiftPromised,
                    Effect::gain_keyword(permanents(), Keyword::Indestructible),
                ),
            ]),
        )
}
