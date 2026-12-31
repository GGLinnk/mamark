import type { ErrorName } from '../engine/error/error-codes';
import {
  DENSITY, FONT_SIZE, MAX_FONT_BYTES, MAX_INPUT_BYTES, MAX_LABEL_CHARACTERS, OPACITY, SECRET_KEY_BYTES,
} from '../options/limits';

const BYTES_PER_MEBIBYTE = 1024 * 1024;
const PERCENT = 100;

function percent(ratio: number): number {
  return Math.round(ratio * PERCENT);
}

/* Texts of a refusal the interface and the engine can both make. */
const IMAGE_TOO_LARGE = `Fichier trop volumineux (${MAX_INPUT_BYTES / BYTES_PER_MEBIBYTE} Mio maximum).`;
const UNSUPPORTED_IMAGE = 'Formats pris en charge : PNG, JPEG et WebP.';
const FONT_TOO_LARGE = `Police trop volumineuse (${MAX_FONT_BYTES / BYTES_PER_MEBIBYTE} Mio maximum).`;
const SETTINGS_TOO_LARGE = 'Les réglages dépassent la limite de taille.';
const REQUEST_TOO_LARGE = 'La requête dépasse les limites de taille.';

/**
 * The French texts of the components and of the failures, grouped by the part that shows them.
 *
 * @remarks
 * The default label lives with the default options, as marks are verified with it.
 * The page shell and the web application manifest hold their own texts.
 */
export const french = {
  document: {
    title: 'Mamark · Protection locale',
  },
  header: {
    local: 'Local',
    native: 'Natif',
    web: 'WASM',
  },
  intro: {
    heading: 'Vos documents. Votre contrôle.',
    lead: 'Prévisualisez les filigranes avant de transmettre une copie.',
  },
  modes: {
    navigation: 'Mode de traitement',
    mark: 'Protéger une image',
    verify: 'Vérifier un filigrane',
  },
  actions: {
    processing: 'Traitement local en cours…',
    privacy: 'Aucun document envoyé à un serveur.',
    generate: 'Générer le PNG protégé',
    verify: 'Vérifier l’image',
  },
  status: {
    detected: 'Filigrane correspondant détecté.',
    notDetected: 'Aucune correspondance fiable.',
    exportReady: 'Export prêt. Conservez la clé séparément du document.',
    saved: 'PNG enregistré.',
    saveCancelled: 'Enregistrement annulé.',
    downloadStarted: 'Téléchargement demandé au navigateur.',
  },
  files: {
    imageTooLarge: IMAGE_TOO_LARGE,
    unsupportedImage: UNSUPPORTED_IMAGE,
    fontTooLarge: FONT_TOO_LARGE,
  },
  source: {
    importTitle: 'Importer une image',
    importHint: 'PNG, JPEG ou WebP. Glisser-déposer ou sélecteur système.',
    originalKept: 'Original conservé sans modification',
    choose: 'Choisir une image',
    change: 'Changer l’image',
  },
  preview: {
    region: 'Prévisualisation du document',
    visibleHeading: 'Prévisualisation visible',
    verifyingHeading: 'Document à vérifier',
    nativeEngine: 'Moteur Rust natif',
    webEngine: 'Moteur Rust / WASM',
    localProcessing: 'traitement local',
    updating: 'Actualisation…',
    comparison: 'Comparaison',
    before: 'Avant',
    after: 'Après',
    compare: 'Comparer',
    original: 'Original',
    originalAlternative: 'Document original',
    visibleLayer: 'Couche visible',
    visibleLayerUpdating: '(actualisation en cours)',
    previewAlternative: 'Prévisualisation visible',
    rendering: 'Rendu du filigrane…',
    missingText: 'Renseignez le texte pour afficher l’aperçu.',
    zoom: 'Zoom',
    fidelity: 'Disposition de l’export, échantillonnée pour l’affichage. '
      + 'L’export reste en pleine résolution ; le signal invisible y est ajouté séparément.',
    empty: 'Importez une image pour prévisualiser le filigrane avant de l’exporter.',
  },
  settings: {
    markHeading: 'Paramètres du filigrane',
    verifyHeading: 'Identifier le filigrane',
    legend: 'Paramètres de protection',
    opacity: 'Opacité',
    opacityValue: (opacity: number) => `${percent(opacity)} %`,
    density: 'Densité',
    fontSize: 'Taille du texte',
    fontSizeValue: (pixels: number) => `${pixels} px source`,
    crossed: 'Textes croisés multicolores',
    font: 'Police locale facultative',
    removeFont: 'Retirer la police',
    invisible: 'Ajouter le signal invisible à l’export',
  },
  secretKey: {
    label: 'Clé secrète',
    reveal: 'Afficher ou masquer la clé',
    generate: 'Générer une nouvelle clé',
    advice: 'Conservez cette clé séparément. '
      + 'Elle n’est ni enregistrée ni nécessaire à la prévisualisation visible.',
  },
  message: {
    mode: 'Mode du message',
    freeText: 'Texte libre',
    recipientMode: 'Destinataire',
    recipient: 'Destinataire',
    purpose: 'Finalité',
    owner: 'Nom du titulaire (facultatif)',
    validFrom: 'Valable du',
    validUntil: 'Valable au',
    reference: 'Référence (facultative)',
    validityNotice: 'La validité est inscrite sur la copie ; elle ne désactive pas le fichier après cette date.',
    label: 'Texte visible et destinataire',
    placeholder: 'COPIE POUR ORGANISME / USAGE PRÉCIS',
    capacity: (characters: number) =>
      `${characters}/${MAX_LABEL_CHARACTERS} caractères. Ne renseignez pas le numéro de votre pièce.`,
  },
  recipientLabel: {
    missingFields: 'Renseignez le destinataire et la finalité.',
    invalidDate: 'La date de validité est invalide.',
    endBeforeStart: 'La fin de validité précède le début.',
    overCapacity: (characters: number) =>
      `Le message contient ${characters} caractères ; le moteur actuel en accepte ${MAX_LABEL_CHARACTERS}. `
      + 'Rien n’a été tronqué.',
    recipient: (recipient: string) => `COPIE POUR ${recipient}`,
    purpose: (purpose: string) => `USAGE : ${purpose}`,
    owner: (owner: string) => `TITULAIRE : ${owner}`,
    validFrom: (date: string) => `DU ${date}`,
    validUntil: (date: string) => `AU ${date}`,
    reference: (reference: string) => `REF : ${reference}`,
    separator: ' / ',
  },
  appearance: {
    variable: 'Composition variable',
    reproducible: 'Le motif reste identique entre l’aperçu et l’export. '
      + 'Chaque nouvelle image reçoit une composition différente.',
    regenerate: 'Nouvelle composition',
    advanced: 'Réglages avancés de la marque',
    angle: (degrees: number) => `Angle principal : ${degrees}°`,
    angleJitter: (degrees: number) => `Variation des angles : ±${degrees}°`,
    spacingJitter: (ratio: number) => `Variation de placement : ${percent(ratio)} %`,
    sizeJitter: (ratio: number) => `Variation de taille : ${percent(ratio)} %`,
    wave: (ratio: number) => `Ondulation : ${percent(ratio)} %`,
    colorJitter: (ratio: number) => `Variation des couleurs : ${percent(ratio)} %`,
    opacityJitter: (ratio: number) => `Variation d’opacité : ${percent(ratio)} %`,
    varyWeight: 'Varier la graisse',
    varySlant: 'Varier l’inclinaison des caractères',
    notGuaranteed: 'Ces variations utilisent la police sélectionnée. '
      + 'Elles ne constituent pas une protection garantie contre la retouche.',
  },
  result: {
    exportHeading: 'Export protégé',
    exportAlternative: 'Export protégé',
    save: 'Enregistrer le PNG',
    detected: 'Filigrane détecté',
    notDetected: 'Filigrane non détecté',
    agreement: (matchingBits: number, totalBits: number, matchingCarriers: number) =>
      `${matchingBits}/${totalBits} bits · ${percent(matchingCarriers)} % des porteuses concordantes`,
    limit: 'Ce résultat ne prouve ni l’authenticité ni l’intégrité complète du document.',
  },
  failures: {
    incompleteReport: 'Le rapport de vérification est incomplet.',
    fileRead: {
      image: 'L’image choisie ne peut plus être lue. Choisissez-la de nouveau.',
      font: 'La police choisie ne peut plus être lue. Choisissez-la de nouveau.',
    },
    requestTooLarge: {
      image: 'L’image dépasse la limite de taille.',
      font: 'La police dépasse la limite de taille.',
      settings: SETTINGS_TOO_LARGE,
      frame: REQUEST_TOO_LARGE,
    },
    nativeSession: {
      'invalid-identifier': 'Session d’aperçu invalide.',
      closed: 'Session d’aperçu fermée.',
    },
    transportContract: {
      'not-an-object': 'Contrat de transport natif invalide.',
      version: 'Version de transport natif incompatible.',
      encoding: 'Encodage de transport natif inconnu.',
    },
    imageResponse: {
      'too-large': 'Réponse image trop volumineuse.',
      'not-bytes': 'Réponse image invalide.',
      'byte-out-of-range': 'Réponse image hors de la plage des octets.',
      'not-png': 'Réponse PNG invalide.',
    },
    workerResponse: {
      render: 'Réponse de rendu invalide.',
      verification: 'Réponse de vérification invalide.',
    },
    interrupted: {
      requested: 'Traitement interrompu.',
      'worker-failed': 'Le traitement a échoué de manière inattendue.',
      'undecodable-message': 'La réponse du traitement est illisible.',
    },
    previewSource: {
      disposed: 'Prévisualisation fermée.',
      replaced: 'Source d’aperçu remplacée.',
    },
    /* One text for each cause the engine and the application report. */
    engine: {
      Internal: 'Le moteur a rencontré une erreur interne.',
      NullInput: 'Une donnée attendue par le moteur est absente.',
      OptionsTooLarge: SETTINGS_TOO_LARGE,
      UnreadableOptions: 'Les réglages transmis au moteur sont illisibles.',
      UnwritableResult: 'Le résultat du traitement ne peut pas être produit.',
      BlankLabel: 'Le texte du filigrane est vide.',
      LabelTooLong: `Le texte du filigrane dépasse ${MAX_LABEL_CHARACTERS} caractères.`,
      MissingKey: 'Le signal invisible demande une clé secrète.',
      KeyTooShort: `La clé secrète compte moins de ${SECRET_KEY_BYTES.minimum} octets.`,
      KeyTooLong: `La clé secrète dépasse ${SECRET_KEY_BYTES.maximum} octets.`,
      OpacityOutOfRange: `L’opacité doit rester entre ${percent(OPACITY.minimum)} et ${percent(OPACITY.maximum)} %.`,
      DensityOutOfRange: `La densité doit rester entre ${DENSITY.minimum} et ${DENSITY.maximum}.`,
      FontSizeOutOfRange: `La taille du texte doit rester entre ${FONT_SIZE.minimum} et ${FONT_SIZE.maximum} px.`,
      AppearanceOutOfRange: 'Un réglage de la composition variable est hors limites.',
      NoPreviewEdge: 'La taille de l’aperçu est nulle.',
      PreviewEdgeOutOfRange: 'La taille de l’aperçu est hors limites.',
      ImageTooLarge: IMAGE_TOO_LARGE,
      UnreadableImage: 'L’image ne peut pas être lue.',
      UnsupportedFormat: UNSUPPORTED_IMAGE,
      DamagedImage: 'L’image ne peut pas être décodée.',
      TooManyPixels: 'L’image compte trop de pixels.',
      NoPixels: 'L’image ne contient aucun pixel.',
      ImageTooSmall: 'L’image est trop petite pour recevoir le signal invisible.',
      UnwritableImage: 'Le PNG ne peut pas être produit.',
      SideTooLong: 'Un côté de l’image dépasse la longueur autorisée.',
      DecodingTooLarge: 'Le décodage de l’image demande trop de mémoire.',
      SideNotRenderable: 'Un côté de l’image est trop long pour recevoir le marquage.',
      FontTooLarge: FONT_TOO_LARGE,
      InvalidFont: 'Ce fichier n’est pas une police TrueType ou OpenType lisible.',
      SessionEdgeOutOfRange: 'La taille de la session d’aperçu est hors limites.',
      SessionEdgeMismatch: 'L’aperçu demande une autre taille que celle de sa session.',
      RequestHeader: 'La requête transmise à l’application est mal formée.',
      RequestBodyTooLarge: REQUEST_TOO_LARGE,
      EncodedRequestTooLarge: 'La requête encodée dépasse les limites de taille.',
      DecodedRequestTooLarge: 'La requête décodée dépasse les limites de taille.',
      TruncatedRequest: 'La requête transmise à l’application est incomplète.',
      NotPngExport: 'Le fichier à enregistrer n’est pas un PNG.',
      UnreadableEnvelope: 'L’enveloppe de la requête encodée est illisible.',
      UnsupportedTransferVersion: 'La version de transport de la requête n’est pas prise en charge.',
      TransferLimitOverflow: 'La limite d’une requête encodée ne peut pas être calculée.',
      UnreadableEncoding: 'L’encodage Base64 de la requête est invalide.',
      ProcessingTask: 'Le traitement de l’image s’est interrompu.',
      VerificationTask: 'La vérification s’est interrompue.',
      PreparationTask: 'La préparation de l’aperçu s’est interrompue.',
      RenderingTask: 'Le rendu de l’aperçu s’est interrompu.',
      CleanupTask: 'La fermeture de l’aperçu s’est interrompue.',
      ExportTask: 'L’enregistrement s’est interrompu.',
      PreviewStateUnavailable: 'La session d’aperçu est inaccessible.',
      PreviewSessionLimit: 'Aucune nouvelle session d’aperçu ne peut être ouverte.',
      PreviewSessionExpired: 'La session d’aperçu a expiré.',
      OpenDestination: 'La destination choisie ne peut pas être ouverte.',
      SaveDestination: 'Le PNG ne peut pas être écrit à la destination choisie.',
      FinishSave: 'L’écriture du PNG n’a pas pu être terminée.',
    } satisfies Record<ErrorName, string>,
    unknownCode: (code: number, detail: string) => `Le traitement a échoué (erreur ${code} : ${detail}).`,
    unexpected: (detail: string) => `Le traitement a échoué de manière inattendue (${detail}).`,
  },
  shortcuts: {
    chooseImage: 'Alt+Maj+O',
    process: 'Ctrl+Entrée',
    save: 'Ctrl+Maj+Entrée',
    summary: 'Raccourcis clavier : Alt+Maj+O choisit une image, Ctrl+Entrée lance le traitement, '
      + 'Ctrl+Maj+Entrée enregistre le PNG. Sur Mac, ⌘ remplace Ctrl.',
  },
  footer: 'Aucun filigrane n’est impossible à supprimer. '
    + 'Ne transmettez que les informations nécessaires et vérifiez le destinataire.',
};
