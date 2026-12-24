use crate::ids::FLUMPH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Flumph: Defender, flying
// Whenever this creature is dealt damage, you and target opponent each draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLUMPH, "Flumph", "{1}{W}", &["Jellyfish"], 0, 4)
        .with_keywords(&[Keyword::Defender, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text(
                "Whenever this creature is dealt damage, you and target opponent each draw a card.",
            ),
        )
}
