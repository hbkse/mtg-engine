use crate::ids::FAR_AWAY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Far // Away
// Far ({1}{U}, Instant): Return target creature to its owner's hand.
// Away ({2}{B}, Instant): Target player sacrifices a creature of their choice.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = FAR_AWAY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Far", "{1}{U}").spell(
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        CardDefinition::instant(id, "Away", "{2}{B}")
            .spell(
                vec![TargetSpec::player()],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
