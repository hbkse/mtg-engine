use crate::helpers::*;
use crate::ids::SOLDEVI_SENTRY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Soldevi Sentry: {1}: Choose target opponent. Regenerate this creature. When it regenerates this way, that player may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOLDEVI_SENTRY, "Soldevi Sentry", "{1}", &["Soldier"], 1,
1).also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::opponent()],
            Effect::regenerate_and_when(
                Objects::This,
                Effect::ChosenBy {
                    chooser: PlayerRef::Target(0),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(1),
                        }),
                    }),
                },
            ),
        )
        .with_text("{1}: Choose target opponent. Regenerate this creature. When it regenerates this way, that player may draw a card."),
    )
}
