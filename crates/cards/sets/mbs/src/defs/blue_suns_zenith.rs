use crate::ids::BLUE_SUNS_ZENITH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blue Sun's Zenith: Target player draws X cards. Shuffle Blue Sun's Zenith into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLUE_SUNS_ZENITH, "Blue Sun's Zenith", "{X}{U}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::X,
            },
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
