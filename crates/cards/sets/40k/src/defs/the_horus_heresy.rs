use crate::helpers::*;
use crate::ids::THE_HORUS_HERESY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Horus Heresy: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — For each opponent, gain control of up to one target nonlegendary creature that player controls for as long as this Saga remains on the battlefield.
// II — Draw a card for each creature you control but don't own.
// III — Starting with you, each player chooses a creature. Destroy each creature chosen this way.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_HORUS_HERESY, "The Horus Heresy", "{3}{U}{B}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(opponents_creature().not_supertype(Supertype::Legendary)).one_per_controller()],
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::SourceRemainsOnBattlefield,
                    effect: Box::new(Effect::GainControl {
                        what: Objects::EachTarget,
                        player: PlayerRef::Controller,
                        // `ForAsLongAs` replaces the duration.
                        until_end_of_turn: true,
                    }),
                },
            )
            .with_text("I — For each opponent, gain control of up to one target nonlegendary creature that player controls for as long as this Saga remains on the battlefield."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(creatures_you_control().except(ObjectFilter::permanent().you_own())),
                },
            )
            .with_text("II — Draw a card for each creature you control but don't own."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    // Any creature, whoever controls it, even one already
                    // chosen.
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayerStartingWithYou,
                        effect: Box::new(Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::creature(),
                            count: Amount::Fixed(1),
                            add_to_chosen: true,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }),
                    }
                    .named("chosen"),
                    Effect::Destroy(Objects::named("chosen")),
                ]),
            )
            .with_text("III — Starting with you, each player chooses a creature. Destroy each creature chosen this way."),
        )
}
