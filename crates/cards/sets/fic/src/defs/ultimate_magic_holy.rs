use crate::ids::ULTIMATE_MAGIC_HOLY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageShield, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ultimate Magic: Holy: Permanents you control gain indestructible until end of turn. If this spell was cast from exile, prevent all damage that would be dealt to you this turn.
// Foretell {2}{W} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ULTIMATE_MAGIC_HOLY, "Ultimate Magic: Holy", "{2}{W}")
        .with_ability(Ability::foretell("{2}{W}"))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 611.2c: the permanents you control as it resolves.
                Effect::gain_keyword(
                    Objects::Matching(ObjectFilter::permanent().you_control()),
                    Keyword::Indestructible,
                ),
                Effect::when(
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::spell().cast_from(FilterZone::Exile),
                    },
                    DamageShield::to(DamageTo::Players(PlayerRef::Controller)).effect(),
                ),
            ]),
        )
}
