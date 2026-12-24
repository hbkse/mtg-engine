use crate::ids::PROTECT_SERVE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Protect // Serve
// Protect ({2}{W}, Instant): Target creature gets +2/+4 until end of turn.
// Serve ({1}{U}, Instant): Target creature gets -6/-0 until end of turn.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = PROTECT_SERVE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Protect", "{2}{W}")
            .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 4)),
        CardDefinition::instant(id, "Serve", "{1}{U}")
            .spell(vec![TargetSpec::creature()], Effect::pump(0, -6, 0))
            .with_keywords(&[Keyword::Fuse]),
    )
}
