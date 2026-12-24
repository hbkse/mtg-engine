use crate::helpers::*;
use crate::ids::READY_WILLING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ready // Willing
// Ready ({1}{G}{W}, Instant): Creatures you control gain indestructible until end of turn. Untap each creature you control.
// Willing ({1}{W}{B}, Instant): Creatures you control gain deathtouch and lifelink until end of turn.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = READY_WILLING;
    let yours = || Objects::Matching(creatures_you_control());
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Ready", "{1}{G}{W}").spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(yours(), Keyword::Indestructible),
                Effect::Untap(yours()),
            ]),
        ),
        CardDefinition::instant(id, "Willing", "{1}{W}{B}")
            .spell(
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(yours(), Keyword::Deathtouch),
                    Effect::gain_keyword(yours(), Keyword::Lifelink),
                ]),
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
