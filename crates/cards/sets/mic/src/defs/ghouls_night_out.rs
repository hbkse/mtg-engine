use crate::helpers::*;
use crate::ids::GHOULS_NIGHT_OUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Ghouls' Night Out: For each player, choose a creature card in that player's graveyard. Put those cards onto the battlefield under your control. They're black Zombies in addition to their other colors and types and they gain decayed. (A creature with decayed can't block. When it attacks, sacrifice it at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GHOULS_NIGHT_OUT, "Ghouls' Night Out", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .owned_by(ControllerFilter::ThatPlayer),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("chosen"),
            // Rule 611.2e: they're black Zombies as they enter.
            Effect::EntersWith {
                what: Objects::named("chosen"),
                changes: CharacteristicChanges {
                    add_colors: vec![Color::Black],
                    add_subtypes: strings(&["Zombie"]),
                    ..Default::default()
                },
            },
            Effect::put_onto_battlefield(Objects::named("chosen")).named("entered"),
            // "They gain decayed": once they're there.
            gains_keyword_indefinitely(Objects::named("entered"), Keyword::Decayed),
        ]),
    )
}
